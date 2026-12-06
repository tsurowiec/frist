use laravel::time::Timestamp;
use laravel::time::civil::Date;

pub mod dashboard;
pub mod departments;
pub mod employees;
pub mod positions;
pub mod quotes;

/// The point in bitemporal time to look from: what was in effect on `change`, as known at `known`.
#[laravel::query]
pub struct AsOf {
    pub change: Option<Date>,
    pub known: Option<Timestamp>,
}

impl AsOf {
    pub fn change(&self) -> Date {
        self.change.unwrap_or_else(laravel::time::today)
    }

    pub fn known(&self) -> Timestamp {
        self.known.unwrap_or_else(|| laravel::now().timestamp())
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct ArchiveForm {
    #[validate(required)]
    pub valid_since: Date,
}
