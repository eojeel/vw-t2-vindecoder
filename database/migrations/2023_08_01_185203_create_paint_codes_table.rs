use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("paint_codes", |table| {
            table.id();
            table.string("plate_code");
            table.string("color_code").nullable();
            table.string("german_name").nullable();
            table.string("english_name").nullable();
            table.text("remarks").nullable();
            table.timestamps();
        })
        .await
}
