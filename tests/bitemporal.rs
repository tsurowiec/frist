use std::collections::HashMap;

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

async fn version(code: Uuid, valid_since: &str, known: &str, name: &str) -> laravel::Result<Employee> {
    create!(Employee::factory() {
        code,
        valid_since: day(valid_since),
        created_at: at(known),
        name,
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

async fn name(code: Uuid, change: &str, known: &str) -> laravel::Result<Option<String>> {
    Ok(Employee::find_as_of(code, day(change), at(known))
        .await?
        .map(|employee| employee.name))
}

#[laravel::test]
async fn the_version_in_effect_on_the_change_date_is_chosen(_app: Application) -> laravel::Result<()> {
    let code = laravel::str::uuid7();
    version(code, "2026-01-01", "2026-01-01", "Ada").await?;
    version(code, "2026-06-01", "2026-01-01", "Grace").await?;

    assert_eq!(name(code, "2025-12-31", "2026-12-01").await?, None);
    assert_eq!(name(code, "2026-01-01", "2026-12-01").await?.as_deref(), Some("Ada"));
    assert_eq!(name(code, "2026-05-31", "2026-12-01").await?.as_deref(), Some("Ada"));
    assert_eq!(name(code, "2026-06-01", "2026-12-01").await?.as_deref(), Some("Grace"));

    Ok(())
}

#[laravel::test]
async fn a_correction_is_seen_only_once_it_is_known(_app: Application) -> laravel::Result<()> {
    let code = laravel::str::uuid7();
    version(code, "2026-01-01", "2026-01-01", "Ada").await?;
    version(code, "2026-01-01", "2026-03-01", "Linus").await?;

    assert_eq!(name(code, "2026-02-01", "2026-02-01").await?.as_deref(), Some("Ada"));
    assert_eq!(name(code, "2026-02-01", "2026-03-01").await?.as_deref(), Some("Linus"));

    Ok(())
}

#[laravel::test]
async fn an_archived_entity_does_not_fall_back_to_its_previous_version(_app: Application) -> laravel::Result<()> {
    let code = laravel::str::uuid7();
    version(code, "2026-01-01", "2026-01-01", "Ada").await?;
    tombstone(code, "2026-06-01", "2026-07-01").await?;

    assert_eq!(name(code, "2026-08-01", "2026-08-01").await?, None);
    assert_eq!(name(code, "2026-05-31", "2026-08-01").await?.as_deref(), Some("Ada"));
    assert_eq!(name(code, "2026-08-01", "2026-06-30").await?.as_deref(), Some("Ada"));

    Ok(())
}

#[laravel::test]
async fn a_later_version_revives_an_archived_entity(_app: Application) -> laravel::Result<()> {
    let code = laravel::str::uuid7();
    version(code, "2026-01-01", "2026-01-01", "Ada").await?;
    tombstone(code, "2026-03-01", "2026-03-01").await?;
    version(code, "2026-09-01", "2026-03-01", "Grace").await?;

    assert_eq!(name(code, "2026-04-01", "2026-12-01").await?, None);
    assert_eq!(name(code, "2026-09-01", "2026-12-01").await?.as_deref(), Some("Grace"));

    Ok(())
}

#[laravel::test]
async fn rows_recorded_at_the_same_moment_yield_one_version(_app: Application) -> laravel::Result<()> {
    let code = laravel::str::uuid7();
    let one = version(code, "2026-01-01", "2026-01-01", "Ada").await?;
    let other = version(code, "2026-01-01", "2026-01-01", "Linus").await?;

    let found = Employee::as_of(day("2026-02-01"), at("2026-02-01")).get().await?;

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, one.id.max(other.id));

    Ok(())
}

#[laravel::test]
async fn chained_filters_apply_to_the_chosen_versions_only(_app: Application) -> laravel::Result<()> {
    let renamed = laravel::str::uuid7();
    version(renamed, "2026-01-01", "2026-01-01", "Ada").await?;
    version(renamed, "2026-06-01", "2026-01-01", "Grace").await?;
    let ada = version(laravel::str::uuid7(), "2026-01-01", "2026-01-01", "Ada").await?;

    let adas = Employee::as_of(day("2026-07-01"), at("2026-07-01"))
        .filter(Employee::name.eq("Ada"))
        .get()
        .await?;

    assert_eq!(adas.iter().map(|e| e.code).collect::<Vec<_>>(), [ada.code]);

    Ok(())
}

#[laravel::test]
async fn current_reads_today_as_known_now(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-05-01"));
    let code = laravel::str::uuid7();
    version(code, "2026-04-01", "2026-04-01", "Ada").await?;
    version(code, "2026-06-01", "2026-04-01", "Grace").await?;

    let current = Employee::current().get().await?;

    assert_eq!(current.len(), 1);
    assert_eq!(current[0].name, "Ada");

    Ok(())
}

#[laravel::test]
async fn history_lists_every_row_in_the_order_it_applies(_app: Application) -> laravel::Result<()> {
    let code = laravel::str::uuid7();
    let later = version(code, "2026-06-01", "2026-01-01", "Grace").await?;
    let correction = version(code, "2026-01-01", "2026-03-01", "Linus").await?;
    let first = version(code, "2026-01-01", "2026-01-01", "Ada").await?;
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
    let employee = version(laravel::str::uuid7(), "2026-01-01", "2026-01-01", "Ada").await?;

    let tombstone = employee.archive(day("2026-04-01")).await?;

    assert_ne!(tombstone.id, employee.id);
    assert_eq!(tombstone.code, employee.code);
    assert_eq!(tombstone.name, employee.name);
    assert_eq!(tombstone.position_id, employee.position_id);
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
    version(code, "2026-01-01", "2026-01-01", "Ada").await?;
    version(code, "2026-06-01", "2026-01-01", "Grace").await?;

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
    let first = version(code, "2026-01-01", "2026-01-01", "Ada").await?;
    version(code, "2026-06-01", "2026-01-01", "Grace").await?;

    assert!(first.archive(day("2026-03-01")).await.is_err());
    assert_eq!(Employee::history(code).count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn many_entities_are_found_by_code_at_once(_app: Application) -> laravel::Result<()> {
    let (renamed, later, missing) = (laravel::str::uuid7(), laravel::str::uuid7(), laravel::str::uuid7());
    version(renamed, "2026-01-01", "2026-01-01", "Ada").await?;
    version(renamed, "2026-06-01", "2026-01-01", "Grace").await?;
    version(later, "2026-09-01", "2026-01-01", "Linus").await?;

    let found = Employee::find_many_as_of([renamed, later, missing], day("2026-07-01"), at("2026-07-01")).await?;

    assert_eq!(found.len(), 1);
    assert_eq!(found[&renamed].name, "Grace");

    Ok(())
}

#[laravel::test]
async fn counts_follow_the_versions_in_effect(_app: Application) -> laravel::Result<()> {
    let (a, b, empty) = (laravel::str::uuid7(), laravel::str::uuid7(), laravel::str::uuid7());
    let member = async |code: Uuid, valid_since: &str, known: &str, department: Option<Uuid>, archived: bool| {
        create!(Employee::factory() {
            code,
            valid_since: day(valid_since),
            created_at: at(known),
            department_code: department,
            archived,
        })
        .await
    };
    let (mover, stayer, leaver, corrected) = (
        laravel::str::uuid7(),
        laravel::str::uuid7(),
        laravel::str::uuid7(),
        laravel::str::uuid7(),
    );
    member(mover, "2026-01-01", "2026-01-01", Some(a), false).await?;
    member(mover, "2026-06-01", "2026-01-01", Some(b), false).await?;
    member(stayer, "2026-01-01", "2026-01-01", Some(a), false).await?;
    member(leaver, "2026-01-01", "2026-01-01", Some(a), false).await?;
    member(leaver, "2026-05-01", "2026-01-01", Some(a), true).await?;
    member(corrected, "2026-01-01", "2026-01-01", Some(a), false).await?;
    member(corrected, "2026-01-01", "2026-08-01", Some(b), false).await?;
    member(laravel::str::uuid7(), "2026-01-01", "2026-01-01", None, false).await?;

    let counts = async |change: &str, known: &str| {
        Employee::count_as_of_by("department_code", [a, b, empty], day(change), at(known)).await
    };

    assert_eq!(
        counts("2026-02-01", "2026-12-01").await?,
        HashMap::from([(a, 3), (b, 1)])
    );
    assert_eq!(
        counts("2026-07-01", "2026-07-01").await?,
        HashMap::from([(a, 2), (b, 1)])
    );
    assert_eq!(
        counts("2026-07-01", "2026-12-01").await?,
        HashMap::from([(a, 1), (b, 2)])
    );

    Ok(())
}
