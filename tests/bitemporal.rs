use app::models::{Bitemporal, Employee};
use laravel::db;
use laravel::model::create;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

fn day(date: &str) -> Date {
    date.parse().unwrap()
}

fn at(date: &str) -> Timestamp {
    format!("{date}T12:00:00Z").parse().unwrap()
}

async fn version(code: Uuid, valid_since: &str, known: &str, position: &str) -> laravel::Result<Employee> {
    create!(Employee::factory() {
        code,
        valid_since: day(valid_since),
        created_at: at(known),
        position,
    })
    .await
}

async fn tombstone(code: Uuid, valid_since: &str, known: &str) -> laravel::Result<Employee> {
    create!(Employee::factory() {
        code,
        valid_since: day(valid_since),
        created_at: at(known),
        archived: true,
    })
    .await
}

async fn position(code: Uuid, change: &str, known: &str) -> laravel::Result<Option<String>> {
    Ok(Employee::find_as_of(code, day(change), at(known))
        .await?
        .map(|employee| employee.position))
}

#[laravel::test]
async fn the_version_in_effect_on_the_change_date_is_chosen(_app: Application) -> laravel::Result<()> {
    let code = laravel::str::uuid7();
    version(code, "2026-01-01", "2026-01-01", "Engineer").await?;
    version(code, "2026-06-01", "2026-01-01", "Manager").await?;

    assert_eq!(position(code, "2025-12-31", "2026-12-01").await?, None);
    assert_eq!(
        position(code, "2026-01-01", "2026-12-01").await?.as_deref(),
        Some("Engineer")
    );
    assert_eq!(
        position(code, "2026-05-31", "2026-12-01").await?.as_deref(),
        Some("Engineer")
    );
    assert_eq!(
        position(code, "2026-06-01", "2026-12-01").await?.as_deref(),
        Some("Manager")
    );

    Ok(())
}

#[laravel::test]
async fn a_correction_is_seen_only_once_it_is_known(_app: Application) -> laravel::Result<()> {
    let code = laravel::str::uuid7();
    version(code, "2026-01-01", "2026-01-01", "Engineer").await?;
    version(code, "2026-01-01", "2026-03-01", "Designer").await?;

    assert_eq!(
        position(code, "2026-02-01", "2026-02-01").await?.as_deref(),
        Some("Engineer")
    );
    assert_eq!(
        position(code, "2026-02-01", "2026-03-01").await?.as_deref(),
        Some("Designer")
    );

    Ok(())
}

#[laravel::test]
async fn an_archived_entity_does_not_fall_back_to_its_previous_version(_app: Application) -> laravel::Result<()> {
    let code = laravel::str::uuid7();
    version(code, "2026-01-01", "2026-01-01", "Engineer").await?;
    tombstone(code, "2026-06-01", "2026-07-01").await?;

    assert_eq!(position(code, "2026-08-01", "2026-08-01").await?, None);
    assert_eq!(
        position(code, "2026-05-31", "2026-08-01").await?.as_deref(),
        Some("Engineer")
    );
    assert_eq!(
        position(code, "2026-08-01", "2026-06-30").await?.as_deref(),
        Some("Engineer")
    );

    Ok(())
}

#[laravel::test]
async fn a_later_version_revives_an_archived_entity(_app: Application) -> laravel::Result<()> {
    let code = laravel::str::uuid7();
    version(code, "2026-01-01", "2026-01-01", "Engineer").await?;
    tombstone(code, "2026-03-01", "2026-03-01").await?;
    version(code, "2026-09-01", "2026-03-01", "Manager").await?;

    assert_eq!(position(code, "2026-04-01", "2026-12-01").await?, None);
    assert_eq!(
        position(code, "2026-09-01", "2026-12-01").await?.as_deref(),
        Some("Manager")
    );

    Ok(())
}

#[laravel::test]
async fn rows_recorded_at_the_same_moment_yield_one_version(_app: Application) -> laravel::Result<()> {
    let code = laravel::str::uuid7();
    let one = version(code, "2026-01-01", "2026-01-01", "Engineer").await?;
    let other = version(code, "2026-01-01", "2026-01-01", "Designer").await?;

    let found = Employee::as_of(day("2026-02-01"), at("2026-02-01")).get().await?;

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, one.id.max(other.id));

    Ok(())
}

#[laravel::test]
async fn chained_filters_apply_to_the_chosen_versions_only(_app: Application) -> laravel::Result<()> {
    let promoted = laravel::str::uuid7();
    version(promoted, "2026-01-01", "2026-01-01", "Engineer").await?;
    version(promoted, "2026-06-01", "2026-01-01", "Manager").await?;
    let engineer = version(laravel::str::uuid7(), "2026-01-01", "2026-01-01", "Engineer").await?;

    let engineers = Employee::as_of(day("2026-07-01"), at("2026-07-01"))
        .filter(Employee::position.eq("Engineer"))
        .get()
        .await?;

    assert_eq!(engineers.iter().map(|e| e.code).collect::<Vec<_>>(), [engineer.code]);

    Ok(())
}

#[laravel::test]
async fn current_reads_today_as_known_now(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-05-01"));
    let code = laravel::str::uuid7();
    version(code, "2026-04-01", "2026-04-01", "Engineer").await?;
    version(code, "2026-06-01", "2026-04-01", "Manager").await?;

    let current = Employee::current().get().await?;

    assert_eq!(current.len(), 1);
    assert_eq!(current[0].position, "Engineer");

    Ok(())
}

#[laravel::test]
async fn history_lists_every_row_in_the_order_it_applies(_app: Application) -> laravel::Result<()> {
    let code = laravel::str::uuid7();
    let later = version(code, "2026-06-01", "2026-01-01", "Manager").await?;
    let correction = version(code, "2026-01-01", "2026-03-01", "Designer").await?;
    let first = version(code, "2026-01-01", "2026-01-01", "Engineer").await?;
    let end = tombstone(code, "2026-09-01", "2026-09-01").await?;
    version(laravel::str::uuid7(), "2026-01-01", "2026-01-01", "Other").await?;

    let history = Employee::history(code).get().await?;

    assert_eq!(
        history.iter().map(|e| e.id).collect::<Vec<_>>(),
        [first.id, correction.id, later.id, end.id]
    );

    Ok(())
}

#[laravel::test]
async fn archiving_records_a_tombstone_copying_the_version(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-05-01"));
    let employee = version(laravel::str::uuid7(), "2026-01-01", "2026-01-01", "Engineer").await?;

    let tombstone = employee.archive(day("2026-04-01")).await?;

    assert_ne!(tombstone.id, employee.id);
    assert_eq!(tombstone.code, employee.code);
    assert_eq!(tombstone.name, employee.name);
    assert_eq!(tombstone.position, employee.position);
    assert_eq!(tombstone.salary, employee.salary);
    assert_eq!(tombstone.valid_since, day("2026-04-01"));
    assert_eq!(tombstone.created_at, at("2026-05-01"));
    assert!(tombstone.archived);
    assert!(!Employee::find_or_fail(employee.id).await?.archived);

    Ok(())
}

#[laravel::test]
async fn history_may_only_grow_forward(_app: Application) -> laravel::Result<()> {
    let code = laravel::str::uuid7();
    version(code, "2026-01-01", "2026-01-01", "Engineer").await?;
    version(code, "2026-06-01", "2026-01-01", "Manager").await?;

    let check = async |date: &str| db::transaction(async |_| Employee::ensure_appends(code, day(date)).await).await;

    assert!(check("2026-05-31").await.is_err());
    assert!(check("2026-06-01").await.is_ok());
    assert!(check("2026-06-02").await.is_ok());
    assert!(
        Employee::ensure_appends(laravel::str::uuid7(), day("2000-01-01"))
            .await
            .is_ok()
    );

    Ok(())
}

#[laravel::test]
async fn archiving_may_not_go_back_in_history(_app: Application) -> laravel::Result<()> {
    let code = laravel::str::uuid7();
    let first = version(code, "2026-01-01", "2026-01-01", "Engineer").await?;
    version(code, "2026-06-01", "2026-01-01", "Manager").await?;

    assert!(first.archive(day("2026-03-01")).await.is_err());
    assert_eq!(Employee::history(code).count().await?, 2);

    Ok(())
}
