use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("colors", |table| {
            table.id();
            table.string("code");
            table.string("name");
            table.string("hex_code");
            table.timestamps();
        })
        .await
}
