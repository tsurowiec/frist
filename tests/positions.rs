use app::models::{Bitemporal, Employee, Position, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_manage_positions(app: Application) {
    app.get("/admin/positions").await.assert_redirect_to("/login");
    app.post("/admin/positions")
        .form([("name", "Engineer")])
        .await
        .assert_redirect_to("/login");
}

#[laravel::test]
async fn admins_see_every_position(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Position::factory() { name: "Engineer" }).await?;
    create!(Position::factory() { name: "Archivist", active: false }).await?;

    app.get("/admin/positions")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/positions/Index")
        .has_count("positions", 2)
        .equals("positions.0.name", "Archivist")
        .equals("positions.0.active", false);

    Ok(())
}

#[laravel::test]
async fn admins_can_add_a_position(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/admin/positions")
        .acting_as(&user)
        .form([("name", "Engineer")])
        .await
        .assert_redirect_to("/admin/positions");

    app.assert_database_has("positions", json!({ "name": "Engineer", "active": true }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_position_needs_a_new_name(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Position::factory() { name: "Engineer", active: false }).await?;

    for name in ["", "Engineer"] {
        app.post("/admin/positions")
            .acting_as(&user)
            .from("/admin/positions/create")
            .form([("name", name)])
            .await
            .assert_redirect_back_with_errors(&["name"]);
    }

    app.assert_database_count("positions", 1).await;

    Ok(())
}

#[laravel::test]
async fn admins_can_deactivate_and_reactivate_a_position(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let position = Position::factory().create().await?;
    let activation = format!("/admin/positions/{}/activation", position.id);

    app.delete(&activation)
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin/positions");
    assert!(!Position::find_or_fail(position.id).await?.active);

    app.post(&activation)
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin/positions");
    assert!(Position::find_or_fail(position.id).await?.active);

    Ok(())
}

#[laravel::test]
async fn positions_cannot_be_renamed_or_deleted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let position = create!(Position::factory() { name: "Engineer" }).await?;
    let url = format!("/admin/positions/{}", position.id);

    app.put(&url).acting_as(&user).form([("name", "Manager")]).await;
    app.delete(&url).acting_as(&user).await;

    app.assert_database_has("positions", json!({ "id": position.id, "name": "Engineer" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn the_list_counts_who_holds_each_position_today(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let engineer = create!(Position::factory() { name: "Engineer" }).await?;
    let manager = create!(Position::factory() { name: "Manager", active: false }).await?;
    let today = laravel::time::today();
    let promoted = create!(Employee::factory() { valid_since: today, position: &engineer }).await?;
    create!(Employee::factory() { code: promoted.code, valid_since: today, position: &manager }).await?;
    create!(Employee::factory() { valid_since: today, position: &manager }).await?;
    let left = create!(Employee::factory() { valid_since: today, position: &engineer }).await?;
    left.archive(today).await?;

    app.get("/admin/positions")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("positions.0.name", "Engineer")
        .equals("positions.0.employees_count", 0)
        .equals("positions.1.employees_count", 2);

    Ok(())
}
