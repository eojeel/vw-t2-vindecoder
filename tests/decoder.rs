use app::actions::decode_vin;
use app::models::{ModelEngineGearbox, Transmission, Vin};
use app::seeders;
use app::support::plate;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_model_year_comes_from_the_first_digit_of_the_chassis_number() {
    assert_eq!(plate::model_year("01 123 456"), Some(1970));
    assert_eq!(plate::model_year("52 021 474"), Some(1975));
    assert_eq!(plate::model_year("92 051 695"), Some(1979));
    assert_eq!(plate::model_year("X2 021 474"), None);
    assert_eq!(plate::model_year(""), None);
}

#[laravel::test]
async fn the_production_date_comes_from_a_week_and_day_code() {
    // Weeks up to 43 were built in the year before the model year...
    assert_eq!(
        plate::production_date("37 1", Some(1975)),
        "Monday 9th of September 1974"
    );
    assert_eq!(
        plate::production_date("44 1", Some(1975)),
        "Tuesday 28th of October 1975"
    );
    assert_eq!(plate::production_date("37 1", None), "");
}

#[laravel::test]
async fn each_transmission_has_a_label() {
    assert_eq!(Transmission::Manual.label(), "4 Speed Manual");
    assert_eq!(Transmission::Automatic.label(), "4 Speed Automatic");
}

#[laravel::test]
async fn an_unknown_body_code_has_no_model_details(_app: Application) -> laravel::Result<()> {
    assert!(ModelEngineGearbox::details_for("9999 99").await?.is_none());

    Ok(())
}

#[laravel::test]
async fn a_vin_decodes_without_any_reference_data(_app: Application) -> laravel::Result<()> {
    let vin = plate_vin().await?;

    let results = decode_vin(&vin).await?;

    assert_eq!(results.model_year, Some(1975));
    assert!(results.mcodes_1.is_empty());
    assert!(results.color.is_none());
    assert_eq!(results.destination, "");
    assert!(results.model_details.is_none());

    Ok(())
}

#[laravel::test]
async fn a_vin_decodes_against_the_reference_codes(app: Application) -> laravel::Result<()> {
    app.seed(seeders::colors).await;
    app.seed(seeders::mcodes).await;
    app.seed(seeders::paint_codes).await;
    app.seed(seeders::interior_codes).await;
    app.seed(seeders::export_destinations).await;
    app.seed(seeders::model_engine_gearboxes).await;
    let vin = plate_vin().await?;

    let results = decode_vin(&vin).await?;

    assert_eq!(results.production_date, "Monday 9th of September 1974");
    assert_eq!(
        results.mcodes_2.iter().map(|mcode| mcode.code).collect::<Vec<_>>(),
        [100, 161]
    );
    assert_eq!(results.paint_codes[0].plate_code, "J6J6");
    assert_eq!(results.interior_codes[0].code, "51");
    assert_eq!(results.destination, "OR - Austria(Österreich)");
    let details = results.model_details.expect("the 211 delivery van is a known model");
    assert_eq!(details.model_description, "Delivery van, sliding door right, LHD");
    assert_eq!(details.transmission, "4 Speed Manual");

    Ok(())
}

async fn plate_vin() -> laravel::Result<Vin> {
    create!(Vin {
        chassis_number: "52 021 474",
        mcode_1: None::<String>,
        mcode_2: "100 161",
        paint_interior: "J6J651",
        model_year: "37 1",
        production_plan: "7474",
        export_destination: "OR",
        body_engine_model: "2110 11",
    })
    .await
}
