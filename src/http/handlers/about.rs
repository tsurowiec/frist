use laravel::inertia::{self, Page, props};

use crate::models::Quote;

pub async fn show() -> laravel::Result<Page> {
    let quote = Quote::of_the_hour(laravel::now().timestamp()).await?;

    Ok(inertia::render(
        "About",
        props! { quote => quote.map(|quote| quote.body) },
    ))
}
