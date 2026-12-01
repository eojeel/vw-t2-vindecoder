use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("vins", |table| {
            table.id();
            table.string("chassis_number").index();
            table.string("mcode_1").nullable();
            table.string("paint_interior");
            table.string("mcode_2");
            table.string("model_year");
            table.string("production_plan");
            table.string("export_destination");
            table.string("body_engine_model");
            table.timestamps();
        })
        .await
}
