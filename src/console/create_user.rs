use laravel::console::{Console, command};
use laravel::model::create;

use crate::models::User;

/// Create an admin user who can log in at /login.
#[command("user:create")]
pub async fn create_user(console: &mut Console) -> laravel::Result<u8> {
    let name = console.ask("Name").required(true).await?;
    let email = console
        .ask("Email address")
        .required(true)
        .validate(|email: &String| match email.contains('@') {
            true => Ok(()),
            false => Err("Enter an email address."),
        })
        .await?
        .trim()
        .to_lowercase();

    if User::query().filter(User::email.eq(&email)).exists().await? {
        console.error(format!("A user with the email `{email}` already exists."));
        return Ok(1);
    }

    let password = console
        .password("Password")
        .required(true)
        .validate(|password: &String| match password.len() >= 12 {
            true => Ok(()),
            false => Err("Use at least 12 characters."),
        })
        .await?;

    create!(User {
        name: &name,
        email: &email,
        email_verified_at: laravel::now(),
        password: &password,
    })
    .await?;

    console.success(format!("Created {email}."));

    Ok(0)
}
