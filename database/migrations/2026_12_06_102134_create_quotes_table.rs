use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("quotes", |table| {
            table.id();
            table.string("body").length(256);
            table.timestamps();
        })
        .await
}
