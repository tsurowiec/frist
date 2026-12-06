use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

/// A job title employees can hold. Positions are never renamed or deleted, since past employee
/// versions point at them; one that's no longer offered is deactivated instead.
#[model]
pub struct Position {
    pub id: u64,
    pub name: String,
    #[default]
    pub active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Position)]
pub struct PositionFactory;

impl PositionFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Position> {
        create!(Position {
            name: fake.unique().word(),
        })
    }
}
