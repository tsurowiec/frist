use app::models::{Bitemporal, Department, Employee, Position, User};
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
    let engineer = create!(Position::factory() { name: "Engineer" }).await?;
    let manager = create!(Position::factory() { name: "Manager" }).await?;
    let code = laravel::str::uuid7();
    create!(Employee::factory() {
        code,
        valid_since: day("2026-01-01"),
        created_at: at("2026-01-01T09:00:00Z"),
        position: &engineer,
    })
    .await?;
    create!(Employee::factory() {
        code,
        valid_since: day("2026-06-01"),
        created_at: at("2026-01-01T09:00:00Z"),
        position: &manager,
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
        .equals("employees.data.0.position.name", "Engineer");

    app.get("/admin/employees?change=2026-07-01&known=2026-01-31T23:59:00Z")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("employees.data", 1)
        .equals("employees.data.0.position.name", "Manager");

    Ok(())
}

#[laravel::test]
async fn admins_can_add_an_employee(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let engineer = Position::factory().create().await?;

    app.get("/admin/employees/create")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/employees/Create")
        .has_count("positions", 1);

    app.post("/admin/employees")
        .acting_as(&user)
        .form([
            ("valid_since", "2026-01-01"),
            ("name", "Ada Lovelace"),
            ("position_id", engineer.id.to_string().as_str()),
            ("salary", "90000"),
        ])
        .await
        .assert_redirect();

    let employee = Employee::query().sole().await?;
    assert_eq!(employee.name, "Ada Lovelace");
    assert_eq!(employee.position_id, engineer.id);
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
            ("position_id", "999999"),
            ("salary", "-1"),
        ])
        .await
        .assert_redirect_back_with_errors(&["valid_since", "name", "position_id", "salary"]);

    app.assert_database_count("employees", 0).await;

    Ok(())
}

#[laravel::test]
async fn updating_an_employee_records_a_new_version(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let original = Employee::factory().create().await?;
    let manager = Position::factory().create().await?;

    app.get(format!("/admin/employees/{}/edit", original.code))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/employees/Edit")
        .equals("employee.position_id", original.position_id)
        .has_count("positions", 2);

    app.put(format!("/admin/employees/{}", original.code))
        .acting_as(&user)
        .form([
            ("valid_since", "2027-01-01"),
            ("name", original.name.as_str()),
            ("position_id", manager.id.to_string().as_str()),
            ("salary", "120000"),
        ])
        .await
        .assert_redirect_to(format!("/admin/employees/{}", original.code));

    let history = Employee::history(original.code).get().await?;
    assert_eq!(history.len(), 2);
    assert_eq!(history[0].position_id, original.position_id);
    assert_eq!(history[1].position_id, manager.id);
    assert_eq!(history[1].valid_since, day("2027-01-01"));

    Ok(())
}

#[laravel::test]
async fn updating_an_unknown_employee_is_not_found(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let position = Position::factory().create().await?;

    app.put(format!("/admin/employees/{}", laravel::str::uuid7()))
        .acting_as(&user)
        .form([
            ("valid_since", "2027-01-01"),
            ("name", "Ghost"),
            ("position_id", position.id.to_string().as_str()),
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
    let engineer = create!(Position::factory() { name: "Engineer" }).await?;
    let employee = create!(Employee::factory() { position: &engineer }).await?;
    employee.archive(laravel::time::today()).await?;

    app.get(format!("/admin/employees/{}", employee.code))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/employees/Show")
        .has_count("history", 2)
        .equals("history.0.position.name", "Engineer")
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
    let employee = create!(Employee::factory() { valid_since: day("2026-06-01") }).await?;
    let position_id = employee.position_id.to_string();
    let edit = format!("/admin/employees/{}/edit", employee.code);
    let change = |date: &'static str| {
        app.put(format!("/admin/employees/{}", employee.code))
            .acting_as(&user)
            .from(&edit)
            .form([
                ("valid_since", date),
                ("name", employee.name.as_str()),
                ("position_id", position_id.as_str()),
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

#[laravel::test]
async fn only_active_positions_are_offered(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let retired = create!(Position::factory() { active: false }).await?;
    let deactivated = create!(Position::factory() { active: false }).await?;
    let held = create!(Employee::factory() { position: &deactivated }).await?;
    Position::factory().create().await?;

    app.get("/admin/employees/create")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("positions", 1);

    app.get(format!("/admin/employees/{}/edit", held.code))
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("positions", 2);

    app.post("/admin/employees")
        .acting_as(&user)
        .from("/admin/employees/create")
        .form([
            ("valid_since", "2026-01-01"),
            ("name", "Ada Lovelace"),
            ("position_id", retired.id.to_string().as_str()),
            ("salary", "90000"),
        ])
        .await
        .assert_redirect_back_with_errors(&["position_id"]);

    Ok(())
}

#[laravel::test]
async fn an_employee_may_keep_a_deactivated_position(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let deactivated = create!(Position::factory() { active: false }).await?;
    let employee = create!(Employee::factory() { valid_since: day("2026-01-01"), position: &deactivated }).await?;
    let retired = create!(Position::factory() { active: false }).await?;
    let edit = format!("/admin/employees/{}/edit", employee.code);
    let change = |position_id: u64| {
        app.put(format!("/admin/employees/{}", employee.code))
            .acting_as(&user)
            .from(&edit)
            .form([
                ("valid_since", "2026-06-01".to_string()),
                ("name", employee.name.clone()),
                ("position_id", position_id.to_string()),
                ("salary", "100000".to_string()),
            ])
    };

    change(retired.id)
        .await
        .assert_redirect_back_with_errors(&["position_id"]);

    change(employee.position_id)
        .await
        .assert_redirect_to(format!("/admin/employees/{}", employee.code));
    app.assert_database_count("employees", 2).await;

    Ok(())
}

#[laravel::test]
async fn employees_show_their_department_as_of_the_chosen_dates(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let department = create!(Department::factory() {
        valid_since: day("2026-01-01"),
        created_at: at("2026-01-01T09:00:00Z"),
        name: "Sales",
    })
    .await?;
    create!(Department::factory() {
        code: department.code,
        valid_since: day("2026-06-01"),
        created_at: at("2026-01-01T09:00:00Z"),
        name: "Revenue",
    })
    .await?;
    let employee = create!(Employee::factory() {
        valid_since: day("2026-01-01"),
        created_at: at("2026-01-01T09:00:00Z"),
        department_code: department.code,
    })
    .await?;
    let known = "known=2026-12-01T00:00:00Z";

    app.get(format!("/admin/employees?change=2026-02-15&{known}"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("employees.data.0.department.name", "Sales");

    app.get(format!("/admin/employees?change=2026-07-01&{known}"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("employees.data.0.department.name", "Revenue");

    app.get(format!("/admin/employees/{}?change=2026-07-01&{known}", employee.code))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("employee.department.name", "Revenue")
        .equals("history.0.department.name", "Sales");

    Ok(())
}

#[laravel::test]
async fn an_employee_can_only_join_a_department_that_lasts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let position = Position::factory().create().await?;
    let later = create!(Department::factory() { valid_since: day("2026-03-01") }).await?;
    let closing = create!(Department::factory() { valid_since: day("2026-01-01") }).await?;
    closing.archive(day("2026-09-01")).await?;
    let position_id = position.id.to_string();
    let add = |department_code: String| {
        app.post("/admin/employees")
            .acting_as(&user)
            .from("/admin/employees/create")
            .form([
                ("valid_since", "2026-06-01".to_string()),
                ("name", "Ada Lovelace".to_string()),
                ("position_id", position_id.clone()),
                ("department_code", department_code),
                ("salary", "90000".to_string()),
            ])
    };

    add(closing.code.to_string())
        .await
        .assert_redirect_back_with_errors(&["department_code"]);
    app.assert_database_count("employees", 0).await;

    add(later.code.to_string()).await.assert_redirect();
    add(String::new()).await.assert_redirect();

    let mut departments: Vec<_> = Employee::query()
        .get()
        .await?
        .into_iter()
        .map(|employee| employee.department_code)
        .collect();
    departments.sort();
    assert_eq!(departments, [None, Some(later.code)]);

    Ok(())
}
