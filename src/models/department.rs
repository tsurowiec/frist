use laravel::db::{self, Builder};
use laravel::model::{Faker, Fill, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use laravel::validation::invalid;

use crate::models::{Bitemporal, Employee};

#[model]
pub struct Department {
    #[key]
    pub id: Uuid,
    pub code: Uuid,
    pub valid_since: Date,
    #[default]
    pub archived: bool,
    pub name: String,
    pub address: String,
    pub created_at: Timestamp,
}

impl Department {
    /// Records a version of the department, starting a new department when there's no `code`.
    ///
    /// A version may not start before the department's latest one; starting on the same day
    /// corrects it.
    pub async fn record(
        code: Option<Uuid>,
        valid_since: Date,
        version: impl Fill<Department>,
    ) -> laravel::Result<Department> {
        let Some(code) = code else {
            return create!(Department {
                code: laravel::str::uuid7(),
                valid_since,
                ..version
            })
            .await;
        };

        db::transaction(async |_| {
            Self::ensure_appends(code, valid_since).await?;

            create!(Department {
                code,
                valid_since,
                ..version
            })
            .await
        })
        .await
    }

    /// Checks that an employee version starting on `valid_since` may be in this department: it
    /// must be in effect then and not archived later, so it lasts as long as the version does.
    pub async fn ensure_staffable(code: Uuid, valid_since: Date) -> laravel::Result<()> {
        let in_effect = Self::find_as_of(code, valid_since, laravel::now().timestamp())
            .await?
            .is_some();
        let ends = Self::history(code)
            .get()
            .await?
            .last()
            .is_some_and(|latest| latest.archived);

        if !in_effect || ends {
            invalid!(department_code => "This department doesn't exist on that date, or is archived later.");
        }

        Ok(())
    }

    /// Checks that nobody is in the department from `valid_since` on, so it can be archived then.
    ///
    /// Any later employee version pointing at it counts, even one a correction has since replaced,
    /// which errs on the side of refusing.
    pub async fn ensure_unstaffed(code: Uuid, valid_since: Date) -> laravel::Result<()> {
        let staffed_then = Employee::as_of(valid_since, laravel::now().timestamp())
            .filter(Employee::department_code.eq(code))
            .exists()
            .await?;
        let staffed_later = Employee::query()
            .filter(
                Employee::department_code.eq(code)
                    & Employee::valid_since.gt(valid_since)
                    & Employee::archived.eq(false),
            )
            .exists()
            .await?;

        if staffed_then || staffed_later {
            invalid!(valid_since => "Employees are in this department on or after that date. Move them out first.");
        }

        Ok(())
    }
}

impl Bitemporal for Department {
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

#[factory(Department)]
pub struct DepartmentFactory;

impl DepartmentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Department> {
        create!(Department {
            code: laravel::str::uuid7(),
            valid_since: laravel::time::today(),
            name: fake.company(),
            address: fake.street_address(),
        })
    }
}
