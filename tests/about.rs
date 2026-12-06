use std::collections::HashSet;

use app::models::Quote;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, civil::date};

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
async fn the_landing_page_shows_the_quote_of_the_day(app: Application) -> laravel::Result<()> {
    Quote::factory().count(5).create().await?;
    app.travel_to("2026-12-06T09:00:00Z".parse::<Timestamp>()?);

    let quote = Quote::of_the_day(date(2026, 12, 6)).await?.expect("a quote");

    app.get("/").await.assert_inertia().equals("quote", quote.body.as_str());

    app.travel(10.hours());

    app.get("/").await.assert_inertia().equals("quote", quote.body.as_str());

    Ok(())
}

#[laravel::test]
async fn the_quote_changes_from_day_to_day(_app: Application) -> laravel::Result<()> {
    Quote::factory().count(5).create().await?;

    let mut day = date(2026, 1, 1);
    let mut shown = HashSet::new();

    for _ in 0..30 {
        shown.insert(Quote::of_the_day(day).await?.expect("a quote").id);
        day = day.tomorrow()?;
    }

    assert!(shown.len() > 1, "expected several quotes across a month, got {shown:?}");

    Ok(())
}
