use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::Serialize;

use super::{ArchiveForm, AsOf};
use crate::models::{Bitemporal, Department, Employee, Position};

#[laravel::input(fills = Employee)]
#[validate(authenticated)]
pub struct EmployeeForm {
    #[validate(required)]
    pub valid_since: Date,
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, exists(Position::id))]
    pub position_id: u64,
    pub department_code: Option<Uuid>,
    #[validate(required, min_value(0))]
    pub salary: i64,
}

/// An employee version with its department as of the same point in time.
#[derive(Serialize)]
pub struct Placed {
    #[serde(flatten)]
    employee: Employee,
    department: Option<Department>,
}

pub async fn index(Query(as_of): Query<AsOf>) -> laravel::Result<Page> {
    let (change, known) = (as_of.change(), as_of.known());
    let employees = Employee::as_of(change, known)
        .with(Employee::position)
        .order_by(Employee::name.asc())
        .order_by(Employee::code.asc())
        .paginate(25)
        .await?
        .with_query_string();
    let codes = employees.items().iter().filter_map(|employee| employee.department_code);
    let departments = Department::find_many_as_of(codes, change, known).await?;
    let employees = employees.map(|employee| Placed {
        department: employee
            .department_code
            .and_then(|code| departments.get(&code).cloned()),
        employee,
    });

    Ok(inertia::render(
        "admin/employees/Index",
        props! { employees, change, known, today => laravel::time::today() },
    ))
}

pub async fn create() -> laravel::Result<Page> {
    let positions = offered_positions(None).await?;
    let departments = current_departments().await?;

    Ok(inertia::render(
        "admin/employees/Create",
        props! { positions, departments, today => laravel::time::today() },
    ))
}

pub async fn store(Valid(form): Valid<EmployeeForm>) -> laravel::Result<Redirect> {
    ensure_offered(form.position_id, None).await?;
    ensure_staffable(form.department_code, form.valid_since).await?;
    let employee = Employee::record(None, form.valid_since, form).await?;

    Ok(redirect!(show, employee.code))
}

pub async fn show(Params(code): Params<Uuid>, Query(as_of): Query<AsOf>) -> laravel::Result<Page> {
    let (change, known) = (as_of.change(), as_of.known());
    let versions = Employee::history(code).with(Employee::position).get().await?;
    laravel::abort_if(versions.is_empty(), 404)?;
    let employee = Employee::as_of(change, known)
        .with(Employee::position)
        .filter(Employee::code.eq(code))
        .first()
        .await?;
    let employee = match employee {
        Some(employee) => Some(place(employee, change, known).await?),
        None => None,
    };

    let mut history = Vec::with_capacity(versions.len());
    for version in versions {
        let valid_since = version.valid_since;
        history.push(place(version, valid_since, known).await?);
    }

    Ok(inertia::render(
        "admin/employees/Show",
        props! { code, employee, history, change, known },
    ))
}

pub async fn edit(Params(code): Params<Uuid>) -> laravel::Result<Page> {
    let employee = current(code).await?;
    let latest = Employee::latest_valid_since(code).await?;
    let positions = offered_positions(Some(employee.position_id)).await?;
    let departments = current_departments().await?;

    Ok(inertia::render(
        "admin/employees/Edit",
        props! { employee, latest, positions, departments, today => laravel::time::today() },
    ))
}

pub async fn update(Params(code): Params<Uuid>, Valid(form): Valid<EmployeeForm>) -> laravel::Result<Redirect> {
    let latest = Employee::history(code).get().await?.pop().or_abort(404)?;
    ensure_offered(form.position_id, Some(latest.position_id)).await?;
    ensure_staffable(form.department_code, form.valid_since).await?;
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

async fn place(employee: Employee, change: Date, known: Timestamp) -> laravel::Result<Placed> {
    let department = match employee.department_code {
        Some(code) => Department::find_as_of(code, change, known).await?,
        None => None,
    };

    Ok(Placed { employee, department })
}

async fn current_departments() -> laravel::Result<Vec<Department>> {
    Department::current().order_by(Department::name.asc()).get().await
}

async fn ensure_staffable(department_code: Option<Uuid>, valid_since: Date) -> laravel::Result<()> {
    match department_code {
        Some(code) => Department::ensure_staffable(code, valid_since).await,
        None => Ok(()),
    }
}

/// The active positions, plus the one an employee already holds, which they may keep after it's
/// deactivated.
async fn offered_positions(held: Option<u64>) -> laravel::Result<Vec<Position>> {
    let offered = match held {
        Some(id) => Position::active.eq(true) | Position::id.eq(id),
        None => Position::active.eq(true),
    };

    Position::query()
        .filter(offered)
        .order_by(Position::name.asc())
        .get()
        .await
}

async fn ensure_offered(position_id: u64, held: Option<u64>) -> laravel::Result<()> {
    let active = Position::query()
        .filter(Position::id.eq(position_id) & Position::active.eq(true))
        .exists()
        .await?;

    if !active && held != Some(position_id) {
        invalid!(position_id => "This position is no longer offered.");
    }

    Ok(())
}
