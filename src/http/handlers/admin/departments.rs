use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::civil::Date;
use serde::Serialize;

use super::{ArchiveForm, AsOf};
use crate::models::{Bitemporal, Department, Employee};

#[laravel::input(fills = Department)]
#[validate(authenticated)]
pub struct DepartmentForm {
    #[validate(required)]
    pub valid_since: Date,
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, max_length(256))]
    pub address: String,
}

/// A department version with its headcount as of the same point in time.
#[derive(Serialize)]
pub struct Staffed {
    #[serde(flatten)]
    department: Department,
    employees_count: i64,
}

pub async fn index(Query(as_of): Query<AsOf>) -> laravel::Result<Page> {
    let (change, known) = (as_of.change(), as_of.known());
    let departments = Department::as_of(change, known)
        .order_by(Department::name.asc())
        .order_by(Department::code.asc())
        .paginate(25)
        .await?
        .with_query_string();
    let codes = departments.items().iter().map(|department| department.code);
    let counts = Employee::count_as_of_by("department_code", codes, change, known).await?;
    let departments = departments.map(|department| Staffed {
        employees_count: counts.get(&department.code).copied().unwrap_or(0),
        department,
    });

    Ok(inertia::render(
        "admin/departments/Index",
        props! { departments, change, known, today => laravel::time::today() },
    ))
}

pub async fn create() -> Page {
    inertia::render("admin/departments/Create", props! { today => laravel::time::today() })
}

pub async fn store(Valid(form): Valid<DepartmentForm>) -> laravel::Result<Redirect> {
    let department = Department::record(None, form.valid_since, form).await?;

    Ok(redirect!(show, department.code))
}

pub async fn show(Params(code): Params<Uuid>, Query(as_of): Query<AsOf>) -> laravel::Result<Page> {
    let (change, known) = (as_of.change(), as_of.known());
    let history = Department::history(code).get().await?;
    laravel::abort_if(history.is_empty(), 404)?;
    let department = Department::find_as_of(code, change, known).await?;
    let employees = Employee::as_of(change, known)
        .with(Employee::position)
        .filter(Employee::department_code.eq(code))
        .order_by(Employee::name.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "admin/departments/Show",
        props! { code, department, employees, history, change, known },
    ))
}

pub async fn edit(Params(code): Params<Uuid>) -> laravel::Result<Page> {
    let department = current(code).await?;
    let latest = Department::latest_valid_since(code).await?;

    Ok(inertia::render(
        "admin/departments/Edit",
        props! { department, latest, today => laravel::time::today() },
    ))
}

pub async fn update(Params(code): Params<Uuid>, Valid(form): Valid<DepartmentForm>) -> laravel::Result<Redirect> {
    laravel::abort_unless(Department::history(code).exists().await?, 404)?;
    Department::record(Some(code), form.valid_since, form).await?;

    Ok(redirect!(show, code))
}

pub async fn destroy(Params(code): Params<Uuid>, Valid(form): Valid<ArchiveForm>) -> laravel::Result<Redirect> {
    let department = current(code).await?;
    Department::ensure_unstaffed(code, form.valid_since).await?;
    department.archive(form.valid_since).await?;

    Ok(redirect!(index))
}

async fn current(code: Uuid) -> laravel::Result<Department> {
    Department::current()
        .filter(Department::code.eq(code))
        .first()
        .await?
        .or_abort(404)
}
