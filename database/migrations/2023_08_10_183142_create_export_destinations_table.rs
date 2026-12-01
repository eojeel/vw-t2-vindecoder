use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("export_destinations", |table| {
            table.id();
            table.string("code");
            table.string("export");
            table.timestamps();
        })
        .await
}
