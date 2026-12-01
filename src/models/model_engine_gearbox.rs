use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
pub enum Transmission {
    #[serde(rename = "M")]
    Manual,
    #[serde(rename = "A")]
    Automatic,
}

impl Transmission {
    pub fn label(self) -> &'static str {
        match self {
            Self::Manual => "4 Speed Manual",
            Self::Automatic => "4 Speed Automatic",
        }
    }
}

#[model(table = "model_engine_gearboxes")]
pub struct ModelEngineGearbox {
    pub id: i64,
    pub model_id: i64,
    pub sale_code: i64,
    pub model_description: String,
    pub engine_spec: String,
    pub transmission_type: Transmission,
    pub engine_code: Option<i64>,
    pub gearbox_code: Option<i64>,
    pub extras: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// The readable model, engine and transmission details shown for a decoded VIN.
#[derive(Clone, Debug, Serialize)]
pub struct ModelDetails {
    pub model_description: String,
    pub engine_spec: String,
    pub transmission: String,
    pub engine_code: Option<i64>,
    pub gearbox_code: Option<i64>,
    pub extras: Option<i64>,
}

impl ModelEngineGearbox {
    /// The details for a body / engine / model code such as "2110 11", or `None` when it is unknown.
    pub async fn details_for(code: &str) -> laravel::Result<Option<ModelDetails>> {
        let model_id: String = code.chars().take(3).collect();
        let sale_code: String = code.chars().skip(2).take(1).collect();

        let (Ok(model_id), Ok(sale_code)) = (model_id.parse::<i64>(), sale_code.parse::<i64>()) else {
            return Ok(None);
        };

        let details = Self::query()
            .filter(Self::model_id.eq(model_id) & Self::sale_code.eq(sale_code))
            .first()
            .await?;

        Ok(details.map(|details| ModelDetails {
            model_description: model_description(model_id).map_or(details.model_description, str::to_owned),
            engine_spec: details.engine_spec,
            transmission: details.transmission_type.label().to_owned(),
            engine_code: details.engine_code,
            gearbox_code: details.gearbox_code,
            extras: details.extras,
        }))
    }
}

fn model_description(model_id: i64) -> Option<&'static str> {
    Some(match model_id {
        211 => "Delivery van, sliding door right, LHD",
        214 => "Delivery van, sliding door left, RHD",
        215 => "Delivery van, sliding door left and right, LHD",
        216 => "Delivery van, sliding door left and right, RHD",
        221 => "Micro bus, 7/8/9 seater, sliding door right, LHD",
        224 => "Micro bus, 8/9 seater, sliding door left, RHD",
        225 => "Micro bus, 7/8/9 seater, sliding door right, LHD",
        228 => "Micro bus, 8/9 seater, sliding door left, RHD",
        231 => "Kombi, sliding door right, LHD",
        234 => "Kombi, sliding door left, RHD",
        235 => "Kombi, sliding door right, sunroof (?), LHD",
        241 => "Micro bus deluxe, 7/8/9 seater, LHD",
        244 => "Micro bus deluxe, 8/9 seater, RHD",
        261 => "Pick-up, Luggage compartment door right, LHD",
        264 => "Pick-up, Luggage compartment door left, RHD",
        265 => "Pick-up, Double cabin, passenger door right, LHD",
        268 => "Pick-up, Double cabin, passenger door left, RHD",
        271 => "Ambulance, cargo door right, LHD",
        274 => "Ambulance, cargo door left, RHD",
        _ => return None,
    })
}
