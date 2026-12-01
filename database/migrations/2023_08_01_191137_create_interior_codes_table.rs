use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("interior_codes", |table| {
            table.id();
            table.string("code");
            table.string("material").nullable();
            table.string("german_name").nullable();
            table.string("english_name").nullable();
            table.text("remarks").nullable();
            table.timestamps();
        })
        .await
}
