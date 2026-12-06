//! Append-only, bitemporal history for models.
//!
//! Every version of an entity is its own row sharing a `code`. A row says "from `valid_since`
//! on, the entity looks like this", and its `created_at` says when we learned that. Rows are
//! never updated or deleted:
//!
//! - a change inserts a row with a later `valid_since`,
//! - a correction of the latest version inserts a row with its `valid_since` (the later
//!   `created_at` wins),
//! - removal inserts a tombstone row with `archived = true`.
//!
//! History only grows forward: a new row may not start before the latest `valid_since` already
//! recorded for its entity, so a version is never slipped in between existing ones.
//!
//! The model's table needs the columns `id` (UUID key), `code`, `valid_since`, `archived`, and
//! `created_at`. Writing a version stays with each model (`create!` with its own fields), since
//! only it knows them; it must call [`Bitemporal::ensure_appends`] in the same transaction.

use std::collections::HashMap;
use std::hash::Hash;

use laravel::db::sqlx::AssertSqlSafe;
use laravel::db::{self, Builder, Condition, Decode, IntoExpr, Selection, col};
use laravel::model::Model;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use laravel::validation::invalid;

pub trait Bitemporal: Model {
    /// Every stored row of the model, regardless of time.
    fn versions() -> Builder<Self>;

    /// This row's key.
    fn id(&self) -> Uuid;

    /// The entity this row is a version of.
    fn code(&self) -> Uuid;

    /// The version of each entity in effect on `change`, as known at `known`.
    ///
    /// Archived entities are left out. Filters chained onto the result apply to the chosen
    /// versions, never to the versions they replaced.
    fn as_of(change: Date, known: Timestamp) -> Builder<Self> {
        let table = Self::META.table;

        let newer = db::table(format!("{table} as newer")).filter(
            col("newer.code").eq(col(format!("{table}.code")))
                & within("newer", change, known)
                & db::raw!(AssertSqlSafe(format!(
                    "(newer.valid_since, newer.created_at, newer.id) \
                     > ({table}.valid_since, {table}.created_at, {table}.id)"
                ))),
        );

        Self::versions()
            .filter(within(table, change, known) & col(format!("{table}.archived")).eq(false) & !db::exists(newer))
    }

    /// Today's version of each entity, as known now.
    fn current() -> Builder<Self> {
        Self::as_of(laravel::time::today(), laravel::now().timestamp())
    }

    /// One entity's version in effect on `change`, as known at `known`.
    fn find_as_of(
        code: Uuid,
        change: Date,
        known: Timestamp,
    ) -> impl Future<Output = laravel::Result<Option<Self>>> + Send {
        Self::as_of(change, known)
            .filter(col(format!("{}.code", Self::META.table)).eq(code))
            .first()
    }

    /// The versions of the given entities in effect on `change`, as known at `known`, by code.
    ///
    /// Entities with no version then are left out, so look each code up rather than assume it's there.
    fn find_many_as_of(
        codes: impl IntoIterator<Item = Uuid>,
        change: Date,
        known: Timestamp,
    ) -> impl Future<Output = laravel::Result<HashMap<Uuid, Self>>> + Send {
        let codes: Vec<Uuid> = codes.into_iter().collect();
        let found = Self::as_of(change, known)
            .filter(col(format!("{}.code", Self::META.table)).is_in(codes))
            .get();

        async move {
            Ok(found
                .await?
                .into_iter()
                .map(|version| (version.code(), version))
                .collect())
        }
    }

    /// How many entities in effect on `change`, as known at `known`, have each of `values` in
    /// `column`, such as the headcount of each department by `department_code`.
    ///
    /// Values nobody has are left out, so read a missing one as zero.
    fn count_as_of_by<V>(
        column: &str,
        values: impl IntoIterator<Item = V>,
        change: Date,
        known: Timestamp,
    ) -> impl Future<Output = laravel::Result<HashMap<V, i64>>> + Send
    where
        V: IntoExpr + Decode + Eq + Hash + Send + 'static,
    {
        let values: Vec<V> = values.into_iter().collect();
        let chosen = Self::as_of(change, known).filter(col(format!("{}.{column}", Self::META.table)).is_in(values));
        let column = format!("chosen.{column}");
        let counts = db::table(db::sub(chosen, "chosen"))
            .select((col(&column), col("*").count().alias("count")))
            .group_by([col(&column)])
            .get::<(V, i64)>();

        async move { Ok(counts.await?.into_iter().collect()) }
    }

    /// Every row of one entity, tombstones and corrections included, in the order they apply.
    fn history(code: Uuid) -> Builder<Self> {
        Self::versions()
            .filter(col("code").eq(code))
            .order_by(col("valid_since").asc())
            .order_by(col("created_at").asc())
            .order_by(col("id").asc())
    }

    /// The latest `valid_since` recorded for an entity, tombstones included.
    fn latest_valid_since(code: Uuid) -> impl Future<Output = laravel::Result<Option<Date>>> + Send {
        db::table(Self::META.table)
            .filter(col("code").eq(code))
            .order_by(col("valid_since").desc())
            .value("valid_since")
    }

    /// Checks that a new row of `code` starting on `valid_since` doesn't go back in history, and
    /// holds off every other writer of `code` until the transaction ends, so the check stays true
    /// until the row is inserted. Call it inside `db::transaction`, right before inserting.
    ///
    /// Fails with a validation error on `valid_since` when the date is before the latest one.
    fn ensure_appends(code: Uuid, valid_since: Date) -> impl Future<Output = laravel::Result<()>> + Send {
        let key = format!("{}:{code}", Self::META.table);

        async move {
            // A row lock isn't enough: a writer waiting on it wouldn't see the row inserted by the
            // writer it waited for. After this lock, the next query sees everything committed.
            db::query!("SELECT pg_advisory_xact_lock(hashtextextended({key}, 0))")
                .select()
                .await?;

            if let Some(latest) = Self::latest_valid_since(code).await?
                && valid_since < latest
            {
                invalid!(valid_since => format!("The date must be on or after {latest}, when the latest version starts."));
            }

            Ok(())
        }
    }

    /// Records that this entity no longer exists from `valid_since` on, which may not be before
    /// its latest version.
    ///
    /// The tombstone copies this version's values, so it still reads as a complete row.
    fn archive(&self, valid_since: Date) -> impl Future<Output = laravel::Result<Self>> + Send {
        let table = Self::META.table;
        let (source, code) = (self.id(), self.code());
        let id = laravel::str::uuid7();
        let now = laravel::now().timestamp();

        let overrides = |column: &str| -> Option<Selection> {
            match column {
                "id" => Some(db::raw!("{id}").alias("id")),
                "valid_since" => Some(db::raw!("{valid_since}").alias("valid_since")),
                "archived" => Some(db::raw!("true").alias("archived")),
                "created_at" => Some(db::raw!("{now}").alias("created_at")),
                _ => None,
            }
        };

        let columns: Vec<&str> = Self::META.columns.iter().map(|field| field.name).collect();
        let copy = db::table(table)
            .select(
                columns
                    .iter()
                    .map(|column| overrides(column).unwrap_or_else(|| Selection::from(*column)))
                    .collect::<Vec<_>>(),
            )
            .filter(col("id").eq(source));

        async move {
            db::transaction(async |_| {
                Self::ensure_appends(code, valid_since).await?;
                db::table(table).insert_using(columns, copy).await?;

                Self::versions().filter(col("id").eq(id)).first_or_fail().await
            })
            .await
        }
    }
}

fn within(table: &str, change: Date, known: Timestamp) -> Condition {
    col(format!("{table}.valid_since")).le(change) & col(format!("{table}.created_at")).le(known)
}
