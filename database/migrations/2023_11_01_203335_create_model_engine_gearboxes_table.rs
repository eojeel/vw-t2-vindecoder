use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("model_engine_gearboxes", |table| {
            table.id();
            table.integer("model_id").unsigned();
            table.integer("sale_code").unsigned();
            table.string("model_description");
            table.string("engine_spec");
            table.enumeration("transmission_type", ["A", "M"]);
            table.integer("engine_code").unsigned().nullable();
            table.integer("gearbox_code").unsigned().nullable();
            table.integer("extras").unsigned().nullable();
            table.timestamps();
        })
        .await
}
