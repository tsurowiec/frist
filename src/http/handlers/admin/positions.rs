use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Bitemporal, Employee, Position};

pub mod activation;

#[laravel::input(fills = Position)]
#[validate(authenticated)]
pub struct PositionForm {
    #[validate(required, max_length(255), unique(Position::name))]
    pub name: String,
}

/// A position with how many employees hold it today, as known now.
#[derive(Serialize)]
pub struct Held {
    #[serde(flatten)]
    position: Position,
    employees_count: i64,
}

pub async fn index() -> laravel::Result<Page> {
    let positions = Position::query().order_by(Position::name.asc()).get().await?;
    let counts = Employee::count_as_of_by(
        "position_id",
        positions.iter().map(|position| position.id),
        laravel::time::today(),
        laravel::now().timestamp(),
    )
    .await?;
    let positions: Vec<Held> = positions
        .into_iter()
        .map(|position| Held {
            employees_count: counts.get(&position.id).copied().unwrap_or(0),
            position,
        })
        .collect();

    Ok(inertia::render("admin/positions/Index", props! { positions }))
}

pub async fn create() -> Page {
    inertia::render("admin/positions/Create", props! {})
}

pub async fn store(Valid(form): Valid<PositionForm>) -> laravel::Result<Redirect> {
    create!(Position { ..form }).await?;

    Ok(redirect!(index))
}
