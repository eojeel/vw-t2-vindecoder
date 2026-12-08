use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("mcodes", |table| {
            table.id();
            table.integer("code").unsigned().index();
            table.medium_text("description");
            table.timestamps();
        })
        .await
}
