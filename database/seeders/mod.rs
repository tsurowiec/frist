use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Department, Position, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // User::factory().count(10).create().await?;

    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    for name in ["Engineer", "Designer", "Accountant", "Manager"] {
        create!(Position { name }).await?;
    }

    Department::factory().count(2).create().await?;

    Ok(())
}
