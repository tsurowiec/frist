use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("employees", |table| {
            table.uuid("id").primary();
            table.uuid("code");
            table.date("valid_since");
            table.boolean("archived").default(false);
            table.string("name");
            table.string("position");
            table.big_integer("salary");
            table.timestamp("created_at").use_current();

            table.index(["code", "valid_since", "created_at", "id"]);
        })
        .await
}
