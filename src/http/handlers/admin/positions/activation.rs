use laravel::model::update;
use laravel::prelude::*;

use crate::models::Position;

pub async fn store(mut position: Position) -> laravel::Result<Redirect> {
    update!(position { active: true }).await?;

    Ok(redirect!(super::index))
}

pub async fn destroy(mut position: Position) -> laravel::Result<Redirect> {
    update!(position { active: false }).await?;

    Ok(redirect!(super::index))
}
