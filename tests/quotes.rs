use app::models::{Quote, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_manage_quotes(app: Application) {
    app.get("/admin/quotes").await.assert_redirect_to("/login");
    app.post("/admin/quotes")
        .form([("body", "Hello")])
        .await
        .assert_redirect_to("/login");
}

#[laravel::test]
async fn admins_see_the_quotes(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    Quote::factory().count(2).create().await?;

    app.get("/admin/quotes")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/quotes/Index")
        .has_count("quotes.data", 2);

    Ok(())
}

#[laravel::test]
async fn admins_can_add_a_quote(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/admin/quotes")
        .acting_as(&user)
        .form([("body", "Simplicity is prerequisite for reliability.")])
        .await
        .assert_redirect_to("/admin/quotes");

    app.assert_database_has(
        "quotes",
        json!({ "body": "Simplicity is prerequisite for reliability." }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_quote_must_be_present_and_at_most_256_characters(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for body in [String::new(), "a".repeat(257)] {
        app.post("/admin/quotes")
            .acting_as(&user)
            .from("/admin/quotes/create")
            .form([("body", body.as_str())])
            .await
            .assert_redirect_back_with_errors(&["body"]);
    }

    app.post("/admin/quotes")
        .acting_as(&user)
        .form([("body", "a".repeat(256).as_str())])
        .await
        .assert_redirect_to("/admin/quotes");

    app.assert_database_count("quotes", 1).await;

    Ok(())
}

#[laravel::test]
async fn admins_can_edit_a_quote(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let quote = create!(Quote::factory() { body: "Old words" }).await?;

    app.get(format!("/admin/quotes/{}/edit", quote.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/quotes/Edit")
        .equals("quote.body", "Old words");

    app.put(format!("/admin/quotes/{}", quote.id))
        .acting_as(&user)
        .form([("body", "New words")])
        .await
        .assert_redirect_to("/admin/quotes");

    app.assert_database_has("quotes", json!({ "id": quote.id, "body": "New words" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn admins_can_delete_a_quote(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let quote = Quote::factory().create().await?;

    app.delete(format!("/admin/quotes/{}", quote.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin/quotes");

    app.assert_database_count("quotes", 0).await;

    Ok(())
}
