use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn it_creates_an_admin_who_can_log_in(app: Application) -> laravel::Result<()> {
    app.command("user:create")
        .expects_question("Name", "Ada")
        .expects_question("Email address", "Ada@Example.com")
        .expects_password("Password", "correct-horse-battery")
        .await
        .assert_successful();

    app.post("/login")
        .form([("email", "ada@example.com"), ("password", "correct-horse-battery")])
        .await
        .assert_redirect_to("/admin")
        .assert_authenticated();

    Ok(())
}

#[laravel::test]
async fn it_refuses_a_duplicate_email(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "ada@example.com" }).await?;

    app.command("user:create")
        .expects_question("Name", "Ada")
        .expects_question("Email address", "ada@example.com")
        .await
        .assert_failed()
        .assert_error_output_contains("already exists");

    Ok(())
}
