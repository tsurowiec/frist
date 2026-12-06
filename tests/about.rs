use laravel::testing::prelude::*;

#[laravel::test]
async fn the_landing_page_shows_the_about_page(app: Application) {
    app.get("/").await.assert_ok().assert_inertia().component("About");
}
