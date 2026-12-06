use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::Quote;

#[laravel::input(fills = Quote)]
#[validate(authenticated)]
pub struct QuoteForm {
    #[validate(required, max_length(256))]
    pub body: String,
}

pub async fn index() -> laravel::Result<Page> {
    let quotes = Quote::query().order_by(Quote::id.desc()).paginate(25).await?;

    Ok(inertia::render("admin/quotes/Index", props! { quotes }))
}

pub async fn create() -> Page {
    inertia::render("admin/quotes/Create", props! {})
}

pub async fn store(Valid(form): Valid<QuoteForm>) -> laravel::Result<Redirect> {
    create!(Quote { ..form }).await?;

    Ok(redirect!(index))
}

pub async fn edit(quote: Quote) -> Page {
    inertia::render("admin/quotes/Edit", props! { quote })
}

pub async fn update(mut quote: Quote, Valid(form): Valid<QuoteForm>) -> laravel::Result<Redirect> {
    update!(quote { ..form }).await?;

    Ok(redirect!(index))
}

pub async fn destroy(quote: Quote) -> laravel::Result<Redirect> {
    quote.delete().await?;

    Ok(redirect!(index))
}
