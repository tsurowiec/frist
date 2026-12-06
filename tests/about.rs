use std::collections::HashSet;

use app::models::Quote;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

#[laravel::test]
async fn the_landing_page_shows_the_about_page(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("About")
        .equals("quote", json!(null));
}

#[laravel::test]
async fn the_landing_page_shows_the_quote_of_the_hour(app: Application) -> laravel::Result<()> {
    Quote::factory().count(5).create().await?;
    let nine = "2026-12-06T09:00:00Z".parse::<Timestamp>()?;
    app.travel_to(nine);

    let quote = Quote::of_the_hour(nine).await?.expect("a quote");

    app.get("/").await.assert_inertia().equals("quote", quote.body.as_str());

    app.travel(59.minutes());

    app.get("/").await.assert_inertia().equals("quote", quote.body.as_str());

    Ok(())
}

#[laravel::test]
async fn the_quote_changes_from_hour_to_hour(_app: Application) -> laravel::Result<()> {
    Quote::factory().count(5).create().await?;

    let mut hour = "2026-01-01T00:00:00Z".parse::<Timestamp>()?;
    let mut shown = HashSet::new();

    for _ in 0..24 {
        shown.insert(Quote::of_the_hour(hour).await?.expect("a quote").id);
        hour = hour.checked_add(1.hour())?;
    }

    assert!(shown.len() > 1, "expected several quotes across a day, got {shown:?}");

    Ok(())
}
