use app::models::{Bitemporal, Employee, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

fn day(date: &str) -> Date {
    date.parse().unwrap()
}

fn at(time: &str) -> Timestamp {
    time.parse().unwrap()
}

#[laravel::test]
async fn guests_cannot_manage_employees(app: Application) {
    app.get("/admin/employees").await.assert_redirect_to("/login");
    app.post("/admin/employees")
        .form([("name", "Ada")])
        .await
        .assert_redirect_to("/login");
}

#[laravel::test]
async fn admins_see_employees_as_of_the_chosen_dates(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let code = laravel::str::uuid7();
    create!(Employee::factory() {
        code,
        valid_since: day("2026-01-01"),
        created_at: at("2026-01-01T09:00:00Z"),
        position: "Engineer",
    })
    .await?;
    create!(Employee::factory() {
        code,
        valid_since: day("2026-06-01"),
        created_at: at("2026-01-01T09:00:00Z"),
        position: "Manager",
    })
    .await?;
    create!(Employee::factory() {
        valid_since: day("2026-03-01"),
        created_at: at("2026-02-01T09:00:00Z"),
    })
    .await?;

    app.get("/admin/employees?change=2026-02-15&known=2026-12-01T00:00:00Z")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/employees/Index")
        .has_count("employees.data", 1)
        .equals("employees.data.0.position", "Engineer");

    app.get("/admin/employees?change=2026-07-01&known=2026-01-31T23:59:00Z")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("employees.data", 1)
        .equals("employees.data.0.position", "Manager");

    Ok(())
}

#[laravel::test]
async fn admins_can_add_an_employee(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/admin/employees")
        .acting_as(&user)
        .form([
            ("valid_since", "2026-01-01"),
            ("name", "Ada Lovelace"),
            ("position", "Engineer"),
            ("salary", "90000"),
        ])
        .await
        .assert_redirect();

    let employee = Employee::query().sole().await?;
    assert_eq!(employee.name, "Ada Lovelace");
    assert_eq!(employee.valid_since, day("2026-01-01"));
    assert!(!employee.archived);

    Ok(())
}

#[laravel::test]
async fn an_employee_needs_valid_details(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/admin/employees")
        .acting_as(&user)
        .from("/admin/employees/create")
        .form([
            ("valid_since", "not a date"),
            ("name", ""),
            ("position", ""),
            ("salary", "-1"),
        ])
        .await
        .assert_redirect_back_with_errors(&["valid_since", "name", "position", "salary"]);

    app.assert_database_count("employees", 0).await;

    Ok(())
}

#[laravel::test]
async fn updating_an_employee_records_a_new_version(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let original = create!(Employee::factory() { position: "Engineer" }).await?;

    app.get(format!("/admin/employees/{}/edit", original.code))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/employees/Edit")
        .equals("employee.position", "Engineer");

    app.put(format!("/admin/employees/{}", original.code))
        .acting_as(&user)
        .form([
            ("valid_since", "2027-01-01"),
            ("name", original.name.as_str()),
            ("position", "Manager"),
            ("salary", "120000"),
        ])
        .await
        .assert_redirect_to(format!("/admin/employees/{}", original.code));

    let history = Employee::history(original.code).get().await?;
    assert_eq!(history.len(), 2);
    assert_eq!(history[0].position, "Engineer");
    assert_eq!(history[1].position, "Manager");
    assert_eq!(history[1].valid_since, day("2027-01-01"));

    Ok(())
}

#[laravel::test]
async fn updating_an_unknown_employee_is_not_found(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put(format!("/admin/employees/{}", laravel::str::uuid7()))
        .acting_as(&user)
        .form([
            ("valid_since", "2027-01-01"),
            ("name", "Ghost"),
            ("position", "Nobody"),
            ("salary", "1"),
        ])
        .await
        .assert_not_found();

    app.assert_database_count("employees", 0).await;

    Ok(())
}

#[laravel::test]
async fn admins_see_an_employees_history(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let employee = create!(Employee::factory() { position: "Engineer" }).await?;
    employee.archive(laravel::time::today()).await?;

    app.get(format!("/admin/employees/{}", employee.code))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/employees/Show")
        .has_count("history", 2)
        .equals("history.1.archived", true)
        .equals("employee", json!(null));

    app.get(format!("/admin/employees/{}", laravel::str::uuid7()))
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn deleting_an_employee_archives_it(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let employee = create!(Employee::factory() { valid_since: day("2026-01-01") }).await?;

    app.delete(format!("/admin/employees/{}", employee.code))
        .acting_as(&user)
        .form([("valid_since", "2026-12-01")])
        .await
        .assert_redirect_to("/admin/employees");

    app.assert_database_count("employees", 2).await;
    app.assert_database_has(
        "employees",
        json!({ "code": employee.code, "archived": true, "valid_since": "2026-12-01" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_new_version_may_not_start_before_the_latest_one(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let employee = create!(Employee::factory() { valid_since: day("2026-06-01"), position: "Engineer" }).await?;
    let edit = format!("/admin/employees/{}/edit", employee.code);
    let change = |date: &'static str| {
        app.put(format!("/admin/employees/{}", employee.code))
            .acting_as(&user)
            .from(&edit)
            .form([
                ("valid_since", date),
                ("name", employee.name.as_str()),
                ("position", "Manager"),
                ("salary", "1"),
            ])
    };

    change("2026-05-31")
        .await
        .assert_redirect_back_with_errors(&["valid_since"]);
    app.assert_database_count("employees", 1).await;

    change("2026-06-01")
        .await
        .assert_redirect_to(format!("/admin/employees/{}", employee.code));
    app.assert_database_count("employees", 2).await;

    Ok(())
}

#[laravel::test]
async fn archiving_may_not_start_before_the_latest_version(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let employee = create!(Employee::factory() { valid_since: day("2026-06-01") }).await?;

    app.delete(format!("/admin/employees/{}", employee.code))
        .acting_as(&user)
        .from("/admin/employees")
        .form([("valid_since", "2026-05-01")])
        .await
        .assert_redirect_back_with_errors(&["valid_since"]);

    app.assert_database_count("employees", 1).await;

    Ok(())
}
