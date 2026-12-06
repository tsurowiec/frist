use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::{Bitemporal, Employee};

#[laravel::input(fills = Employee)]
#[validate(authenticated)]
pub struct EmployeeForm {
    #[validate(required)]
    pub valid_since: Date,
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, max_length(255))]
    pub position: String,
    #[validate(required, min_value(0))]
    pub salary: i64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ArchiveForm {
    #[validate(required)]
    pub valid_since: Date,
}

/// The point in bitemporal time to look from: what was in effect on `change`, as known at `known`.
#[laravel::query]
pub struct AsOf {
    pub change: Option<Date>,
    pub known: Option<Timestamp>,
}

impl AsOf {
    fn change(&self) -> Date {
        self.change.unwrap_or_else(laravel::time::today)
    }

    fn known(&self) -> Timestamp {
        self.known.unwrap_or_else(|| laravel::now().timestamp())
    }
}

pub async fn index(Query(as_of): Query<AsOf>) -> laravel::Result<Page> {
    let (change, known) = (as_of.change(), as_of.known());
    let employees = Employee::as_of(change, known)
        .order_by(Employee::name.asc())
        .order_by(Employee::code.asc())
        .paginate(25)
        .await?
        .with_query_string();

    Ok(inertia::render(
        "admin/employees/Index",
        props! { employees, change, known, today => laravel::time::today() },
    ))
}

pub async fn create() -> Page {
    inertia::render("admin/employees/Create", props! { today => laravel::time::today() })
}

pub async fn store(Valid(form): Valid<EmployeeForm>) -> laravel::Result<Redirect> {
    let employee = Employee::record(None, form.valid_since, form).await?;

    Ok(redirect!(show, employee.code))
}

pub async fn show(Params(code): Params<Uuid>, Query(as_of): Query<AsOf>) -> laravel::Result<Page> {
    let (change, known) = (as_of.change(), as_of.known());
    let history = Employee::history(code).get().await?;
    laravel::abort_if(history.is_empty(), 404)?;
    let employee = Employee::find_as_of(code, change, known).await?;

    Ok(inertia::render(
        "admin/employees/Show",
        props! { code, employee, history, change, known },
    ))
}

pub async fn edit(Params(code): Params<Uuid>) -> laravel::Result<Page> {
    let employee = current(code).await?;
    let latest = Employee::latest_valid_since(code).await?;

    Ok(inertia::render(
        "admin/employees/Edit",
        props! { employee, latest, today => laravel::time::today() },
    ))
}

pub async fn update(Params(code): Params<Uuid>, Valid(form): Valid<EmployeeForm>) -> laravel::Result<Redirect> {
    laravel::abort_unless(Employee::history(code).exists().await?, 404)?;
    Employee::record(Some(code), form.valid_since, form).await?;

    Ok(redirect!(show, code))
}

pub async fn destroy(Params(code): Params<Uuid>, Valid(form): Valid<ArchiveForm>) -> laravel::Result<Redirect> {
    current(code).await?.archive(form.valid_since).await?;

    Ok(redirect!(index))
}

async fn current(code: Uuid) -> laravel::Result<Employee> {
    Employee::current()
        .filter(Employee::code.eq(code))
        .first()
        .await?
        .or_abort(404)
}
