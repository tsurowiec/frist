use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("positions", |table| {
            table.id();
            table.string("name").unique();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .alter("employees", |table| {
            table.foreign_id("position_id").nullable().constrained().restrict_on_delete();
        })
        .await?;

    tx.query(
        "INSERT INTO positions (name, created_at, updated_at) \
         SELECT DISTINCT position, now(), now() FROM employees",
    )
    .statement()
    .await?;

    tx.query("UPDATE employees SET position_id = positions.id FROM positions WHERE positions.name = employees.position")
        .statement()
        .await?;

    tx.query("ALTER TABLE employees ALTER COLUMN position_id SET NOT NULL")
        .statement()
        .await?;

    tx.schema()
        .alter("employees", |table| {
            table.drop_column("position");
        })
        .await
}
