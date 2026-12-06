use app::models::{Bitemporal, Department, Employee, User};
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
async fn guests_cannot_manage_departments(app: Application) {
    app.get("/admin/departments").await.assert_redirect_to("/login");
    app.post("/admin/departments")
        .form([("name", "Sales")])
        .await
        .assert_redirect_to("/login");
}

#[laravel::test]
async fn admins_see_departments_as_of_the_chosen_dates(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let code = laravel::str::uuid7();
    create!(Department::factory() {
        code,
        valid_since: day("2026-01-01"),
        created_at: at("2026-01-01T09:00:00Z"),
        name: "Sales",
    })
    .await?;
    create!(Department::factory() {
        code,
        valid_since: day("2026-06-01"),
        created_at: at("2026-01-01T09:00:00Z"),
        name: "Revenue",
    })
    .await?;
    create!(Department::factory() {
        valid_since: day("2026-03-01"),
        created_at: at("2026-01-01T09:00:00Z"),
    })
    .await?;

    app.get("/admin/departments?change=2026-02-15&known=2026-12-01T00:00:00Z")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/departments/Index")
        .has_count("departments.data", 1)
        .equals("departments.data.0.name", "Sales");

    app.get("/admin/departments?change=2026-07-01&known=2026-12-01T00:00:00Z")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("departments.data", 2);

    Ok(())
}

#[laravel::test]
async fn admins_can_add_a_department(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/admin/departments")
        .acting_as(&user)
        .form([
            ("valid_since", "2026-01-01"),
            ("name", "Sales"),
            ("address", "1 Market Street, Springfield"),
        ])
        .await
        .assert_redirect();

    let department = Department::query().sole().await?;
    assert_eq!(department.name, "Sales");
    assert_eq!(department.address, "1 Market Street, Springfield");

    Ok(())
}

#[laravel::test]
async fn a_department_needs_a_name_and_a_short_address(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let address = "a".repeat(257);

    app.post("/admin/departments")
        .acting_as(&user)
        .from("/admin/departments/create")
        .form([
            ("valid_since", "2026-01-01"),
            ("name", ""),
            ("address", address.as_str()),
        ])
        .await
        .assert_redirect_back_with_errors(&["name", "address"]);

    app.assert_database_count("departments", 0).await;

    Ok(())
}

#[laravel::test]
async fn updating_a_department_records_a_new_version(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let original = create!(Department::factory() { valid_since: day("2026-01-01"), name: "Sales" }).await?;

    app.put(format!("/admin/departments/{}", original.code))
        .acting_as(&user)
        .form([
            ("valid_since", "2026-06-01"),
            ("name", "Revenue"),
            ("address", original.address.as_str()),
        ])
        .await
        .assert_redirect_to(format!("/admin/departments/{}", original.code));

    let history = Department::history(original.code).get().await?;
    assert_eq!(history.len(), 2);
    assert_eq!(history[1].name, "Revenue");

    Ok(())
}

#[laravel::test]
async fn a_department_shows_its_employees_as_of_the_chosen_dates(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let department = create!(Department::factory() { valid_since: day("2026-01-01") }).await?;
    let code = laravel::str::uuid7();
    create!(Employee::factory() {
        code,
        valid_since: day("2026-01-01"),
        department_code: department.code,
    })
    .await?;
    create!(Employee::factory() { code, valid_since: day("2026-06-01") }).await?;
    let url = |change: &str| format!("/admin/departments/{}?change={change}", department.code);

    app.get(url("2026-02-01"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/departments/Show")
        .has_count("employees", 1)
        .has_count("history", 1);

    app.get(url("2026-07-01"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("employees", 0);

    Ok(())
}

#[laravel::test]
async fn an_empty_department_can_be_archived(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let department = create!(Department::factory() { valid_since: day("2026-01-01") }).await?;

    app.delete(format!("/admin/departments/{}", department.code))
        .acting_as(&user)
        .form([("valid_since", "2026-12-01")])
        .await
        .assert_redirect_to("/admin/departments");

    app.assert_database_has(
        "departments",
        json!({ "code": department.code, "archived": true, "valid_since": "2026-12-01" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_staffed_department_cannot_be_archived(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let department = create!(Department::factory() { valid_since: day("2026-01-01") }).await?;
    let archive = || {
        app.delete(format!("/admin/departments/{}", department.code))
            .acting_as(&user)
            .from("/admin/departments")
            .form([("valid_since", "2026-12-01")])
    };

    let employee = create!(Employee::factory() {
        valid_since: day("2026-01-01"),
        department_code: department.code,
    })
    .await?;
    archive().await.assert_redirect_back_with_errors(&["valid_since"]);

    create!(Employee::factory() { code: employee.code, valid_since: day("2026-06-01") }).await?;
    create!(Employee::factory() {
        valid_since: day("2027-01-01"),
        department_code: department.code,
    })
    .await?;
    archive().await.assert_redirect_back_with_errors(&["valid_since"]);

    app.assert_database_count("departments", 1).await;

    Ok(())
}

#[laravel::test]
async fn the_list_counts_employees_as_of_the_chosen_dates(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let sales = create!(Department::factory() { valid_since: day("2026-01-01"), name: "Sales" }).await?;
    create!(Department::factory() { valid_since: day("2026-01-01"), name: "Support" }).await?;
    let mover = laravel::str::uuid7();
    create!(Employee::factory() { code: mover, valid_since: day("2026-01-01"), department_code: sales.code }).await?;
    create!(Employee::factory() { code: mover, valid_since: day("2026-06-01") }).await?;
    create!(Employee::factory() { valid_since: day("2026-01-01"), department_code: sales.code }).await?;

    app.get("/admin/departments?change=2026-02-01")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("departments.data.0.name", "Sales")
        .equals("departments.data.0.employees_count", 2)
        .equals("departments.data.1.employees_count", 0);

    app.get("/admin/departments?change=2026-07-01")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("departments.data.0.employees_count", 1);

    Ok(())
}
