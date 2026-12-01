use serde::Serialize;

use crate::models::{Color, ExportDestination, InteriorCode, Mcode, ModelDetails, ModelEngineGearbox, PaintCode, Vin};
use crate::support::plate;

/// The readable details decoded from a VIN's plate.
#[derive(Clone, Debug, Serialize)]
pub struct DecodedVin {
    pub model_year: Option<i16>,
    pub production_date: String,
    pub mcodes_1: Vec<Mcode>,
    pub mcodes_2: Vec<Mcode>,
    pub paint_codes: Vec<PaintCode>,
    pub color: Option<Color>,
    pub interior_codes: Vec<InteriorCode>,
    pub destination: String,
    pub model_details: Option<ModelDetails>,
}

pub async fn decode_vin(vin: &Vin) -> laravel::Result<DecodedVin> {
    let model_year = plate::model_year(&vin.chassis_number);
    let paint_codes = PaintCode::for_code(&vin.paint_interior).await?;

    let color = match paint_codes.first().and_then(|paint| paint.color_code.as_deref()) {
        Some(code) => Color::for_code(code).await?,
        None => None,
    };

    Ok(DecodedVin {
        model_year,
        production_date: plate::production_date(&vin.model_year, model_year),
        mcodes_1: Mcode::for_codes(vin.mcode_1.as_deref()).await?,
        mcodes_2: Mcode::for_codes(Some(&vin.mcode_2)).await?,
        paint_codes,
        color,
        interior_codes: InteriorCode::for_code(&vin.paint_interior).await?,
        destination: ExportDestination::label(&vin.export_destination).await?,
        model_details: ModelEngineGearbox::details_for(&vin.body_engine_model).await?,
    })
}
