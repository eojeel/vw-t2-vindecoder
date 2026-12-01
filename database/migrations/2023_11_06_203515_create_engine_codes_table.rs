use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("engine_codes", |table| {
            table.id();
            table.integer("engine_code").unsigned();
            table.string("engine_type");
            table.string("fuel_induction");
            table.string("m_codes").nullable();
            table.string("years").nullable();
            table.timestamps();
        })
        .await
}
