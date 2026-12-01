use app::models::{Color, Vin};
use laravel::model::create;
use laravel::testing::prelude::*;

const PLATE: [(&str, &str); 8] = [
    ("chassis_number", "21 320 123"),
    ("mcode_1", "ABC DEF GHI JKL MNO"),
    ("mcode_2", "123 456 789 012"),
    ("paint_interior", "J2J252"),
    ("model_year", "12 3"),
    ("production_plan", "1234"),
    ("export_destination", "11"),
    ("body_engine_model", "1234 11"),
];

#[laravel::test]
async fn the_decoder_lists_every_bus_colour(app: Application) -> laravel::Result<()> {
    Color::factory().count(3).create().await?;

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Vins/Decoder")
        .has_count("colors", 3)
        .missing("results");

    Ok(())
}

#[laravel::test]
async fn a_malformed_chassis_number_is_rejected(app: Application) {
    app.post("/vins")
        .from("/")
        .form([("chassis_number", "12 123 12")])
        .await
        .assert_redirect_back_with_errors(&["chassis_number"])
        .assert_invalid_messages(&[("chassis_number", "Chassis Number")]);

    app.assert_database_count("vins", 0).await;
}

#[laravel::test]
async fn a_valid_plate_is_stored_and_shown(app: Application) {
    app.post("/vins").form(PLATE).await.assert_redirect_to("/vin/21320123");

    app.assert_database_has(
        "vins",
        json!({ "chassis_number": "21 320 123", "paint_interior": "J2J252" }),
    )
    .await;

    app.get("/vin/21320123")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Vins/Decoder")
        .equals("vin.chassis_number", "21 320 123")
        .equals("results.model_year", 1972)
        .satisfies("vin_url", |url: String| url.ends_with("/vin/21320123"));
}

#[laravel::test]
async fn resubmitting_a_chassis_number_updates_its_plate(app: Application) -> laravel::Result<()> {
    let vin = Vin::factory().create().await?;
    let mut plate = PLATE;
    plate[0].1 = &vin.chassis_number;

    app.post("/vins")
        .form(plate)
        .await
        .assert_redirect_to(format!("/vin/{}", vin.slug()));

    app.assert_database_count("vins", 1).await;
    app.assert_database_has("vins", json!({ "id": vin.id, "paint_interior": "J2J252" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn the_mcode_1_plate_is_optional(app: Application) {
    let plate = PLATE.map(|(field, value)| (field, if field == "mcode_1" { "" } else { value }));

    app.post("/vins").form(plate).await.assert_redirect_to("/vin/21320123");

    app.assert_database_has("vins", json!({ "chassis_number": "21 320 123", "mcode_1": null }))
        .await;
}

#[laravel::test]
async fn a_stored_vin_shows_its_plate_and_bus_colour(app: Application) -> laravel::Result<()> {
    let color = Color::factory().create().await?;
    let vin = Vin::factory().create().await?;

    app.get(format!("/vin/{}", vin.slug()))
        .await
        .assert_ok()
        .assert_inertia()
        .equals("vin.chassis_number", &vin.chassis_number)
        .equals("vin.mcode_1", &vin.mcode_1)
        .equals("vin.paint_interior", &vin.paint_interior)
        .equals("vin.body_engine_model", &vin.body_engine_model)
        .equals("bus_color", &color.hex_code);

    Ok(())
}

#[laravel::test]
async fn a_known_paint_code_paints_the_bus_its_colour(app: Application) -> laravel::Result<()> {
    Color::factory().count(3).create().await?;
    let color = create!(Color {
        code: "L53H",
        name: "Orient Blue",
        hex_code: "#2b4d73"
    })
    .await?;
    laravel::db::table("paint_codes")
        .insert(laravel::db::values! { plate_code: "J2J2", color_code: "L53H" })
        .await?;
    let vin = create!(Vin::factory() { paint_interior: "J2J252" }).await?;

    app.get(format!("/vin/{}", vin.slug()))
        .await
        .assert_inertia()
        .equals("results.color.name", "Orient Blue")
        .equals("bus_color", &color.hex_code);

    Ok(())
}

#[laravel::test]
async fn an_unknown_vin_is_not_found(app: Application) {
    app.get("/vin/99999999").await.assert_status(404);
}

#[laravel::test]
async fn the_vin_list_pages_through_vins_ten_at_a_time(app: Application) -> laravel::Result<()> {
    let vins = Vin::factory().count(30).create().await?;

    app.get("/vins")
        .await
        .assert_inertia()
        .component("Vins/Index")
        .has_count("vins.data", 10)
        .equals("vins.data.0.chassis_number", &vins[0].chassis_number)
        .equals("vins.total", 30);

    app.get("/vins?page=2")
        .await
        .assert_inertia()
        .equals("vins.data.0.chassis_number", &vins[10].chassis_number);

    Ok(())
}
