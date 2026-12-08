use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("export_destinations", |table| {
            table.id();
            table.string("code");
            table.string("export");
            table.timestamps();
        })
        .await
}
