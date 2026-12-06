use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_login_page_renders(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login");
}

#[laravel::test]
async fn admins_can_log_in(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    let response = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    response.assert_redirect_to("/admin").assert_authenticated_as(&user);

    app.get("/admin").with_cookies_from(&response).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn login_attempts_are_throttled(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    for _ in 0..5 {
        app.post("/login")
            .form([("email", user.email.as_str()), ("password", "wrong")])
            .await;
    }

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_too_many_requests()
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn logged_in_admins_skip_the_login_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login").acting_as(&user).await.assert_redirect_to("/admin");

    Ok(())
}

#[laravel::test]
async fn admins_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}
