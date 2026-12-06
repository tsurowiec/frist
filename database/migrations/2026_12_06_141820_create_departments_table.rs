use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("departments", |table| {
            table.uuid("id").primary();
            table.uuid("code");
            table.date("valid_since");
            table.boolean("archived").default(false);
            table.string("name");
            table.string("address").length(256);
            table.timestamp("created_at").use_current();

            table.index(["code", "valid_since", "created_at", "id"]);
        })
        .await?;

    // A department is a whole history of rows sharing a code, so no foreign key can point at it.
    tx.schema()
        .alter("employees", |table| {
            table.uuid("department_code").nullable().index();
        })
        .await
}
