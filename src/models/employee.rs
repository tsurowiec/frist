use laravel::db::{self, Builder};
use laravel::model::{Faker, Fill, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::Bitemporal;

#[model]
pub struct Employee {
    #[key]
    pub id: Uuid,
    pub code: Uuid,
    pub valid_since: Date,
    #[default]
    pub archived: bool,
    pub name: String,
    pub position: String,
    pub salary: i64,
    pub created_at: Timestamp,
}

impl Employee {
    /// Records a version of the employee, starting a new employee when there's no `code`.
    ///
    /// A version may not start before the employee's latest one; starting on the same day
    /// corrects it.
    pub async fn record(
        code: Option<Uuid>,
        valid_since: Date,
        version: impl Fill<Employee>,
    ) -> laravel::Result<Employee> {
        let Some(code) = code else {
            return create!(Employee {
                code: laravel::str::uuid7(),
                valid_since,
                ..version
            })
            .await;
        };

        db::transaction(async |_| {
            Self::ensure_appends(code, valid_since).await?;

            create!(Employee {
                code,
                valid_since,
                ..version
            })
            .await
        })
        .await
    }
}

impl Bitemporal for Employee {
    fn versions() -> Builder<Self> {
        Self::query()
    }

    fn id(&self) -> Uuid {
        self.id
    }

    fn code(&self) -> Uuid {
        self.code
    }
}

#[factory(Employee)]
pub struct EmployeeFactory;

impl EmployeeFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Employee> {
        create!(Employee {
            code: laravel::str::uuid7(),
            valid_since: laravel::time::today(),
            name: fake.name(),
            position: fake
                .pick(&["Engineer", "Designer", "Accountant", "Manager"])
                .to_string(),
            salary: fake.number(30_000..=200_000),
        })
    }
}
