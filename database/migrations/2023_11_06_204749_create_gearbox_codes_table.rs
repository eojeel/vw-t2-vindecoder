use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("gearbox_codes", |table| {
            table.id();
            table.integer("gearbox_code").unsigned();
            table.string("gearbox_description");
            table.string("m_codes").nullable();
            table.string("years").nullable();
            table.timestamps();
        })
        .await
}
