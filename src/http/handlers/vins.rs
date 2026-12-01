use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::actions::decode_vin;
use crate::models::{Color, Vin};

#[laravel::input(fills = Vin)]
#[validate(anyone)]
pub struct VinPlate {
    #[validate(
        required,
        regex(r"^[A-Za-z0-9]{2}\s[A-Za-z0-9]{3}\s[A-Za-z0-9]{3}$"),
        label = "Chassis Number"
    )]
    pub chassis_number: String,
    #[validate(
        regex(r"^[A-Za-z0-9]{3}\s[A-Za-z0-9]{3}\s[A-Za-z0-9]{3}\s[A-Za-z0-9]{3}\s[A-Za-z0-9]{3}$"),
        label = "M-Code"
    )]
    pub mcode_1: Option<String>,
    #[validate(
        required,
        regex(r"^[A-Za-z0-9]{3}\s[A-Za-z0-9]{3}\s[A-Za-z0-9]{3}\s[A-Za-z0-9]{3}$"),
        label = "M-Code"
    )]
    pub mcode_2: String,
    #[validate(required, min_length(6), max_length(6), label = "Paint Code")]
    pub paint_interior: String,
    #[validate(required, regex(r"^[a-zA-Z0-9]{2} [a-zA-Z0-9]$"), label = "Production Date")]
    pub model_year: String,
    #[validate(required, regex(r"^[a-zA-Z0-9]{4}$"), label = "Production Plant")]
    pub production_plan: String,
    #[validate(required, regex(r"^[a-zA-Z0-9]{2}$"), label = "Export Destination")]
    pub export_destination: String,
    #[validate(
        required,
        regex(r"^[a-zA-Z0-9]{4} [a-zA-Z0-9]{2}$"),
        label = "Body Model (Engine & Gearbox) Type"
    )]
    pub body_engine_model: String,
}

pub async fn index() -> laravel::Result<Page> {
    head::merge(Head::new().title("VIN Registry"));

    let vins = Vin::query().order_by(Vin::id).paginate(10).await?;

    Ok(inertia::render("Vins/Index", props! { vins }))
}

pub async fn create() -> laravel::Result<Page> {
    head::merge(Head::new().title("VW T2 (1970-1979) Vin Decoder"));

    let colors = Color::all().await?;

    Ok(inertia::render("Vins/Decoder", props! { colors }))
}

pub async fn store(Valid(plate): Valid<VinPlate>) -> laravel::Result<Redirect> {
    let chassis_number = plate.chassis_number.clone();

    let vin = Vin::update_or_create(Vin::chassis_number.eq(chassis_number), create!(Vin { ..plate })).await?;

    Ok(redirect!(show, vin.slug()))
}

pub async fn show(Params(slug): Params<String>) -> laravel::Result<Page> {
    let vin = Vin::query()
        .filter(Vin::chassis_number.eq(Vin::chassis_number_from_slug(&slug)))
        .first_or_fail()
        .await?;

    head::merge(Head::new().title(format!("VIN {}", vin.chassis_number)));

    let results = decode_vin(&vin).await?;
    let colors = Color::all().await?;

    let bus_color = match &results.color {
        Some(color) => Some(color.hex_code.clone()),
        None => Color::random().await?.map(|color| color.hex_code),
    };

    let vin_url = route!(show, vin.slug())?;

    Ok(inertia::render(
        "Vins/Decoder",
        props! { colors, vin, results, bus_color, vin_url },
    ))
}
