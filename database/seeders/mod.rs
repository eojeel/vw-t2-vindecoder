mod codes;
mod vins;

use laravel::db::seeder;

pub use codes::{
    colors, engine_codes, export_destinations, gearbox_codes, interior_codes, mcodes, model_engine_gearboxes,
    paint_codes,
};
pub use vins::vins;

/// Seed the decoder's reference codes and the known M-plates.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    colors().await?;
    mcodes().await?;
    paint_codes().await?;
    interior_codes().await?;
    export_destinations().await?;
    model_engine_gearboxes().await?;
    engine_codes().await?;
    gearbox_codes().await?;
    vins().await?;

    Ok(())
}

fn records<T: serde::de::DeserializeOwned>(csv: &str) -> laravel::Result<Vec<T>> {
    Ok(csv::Reader::from_reader(csv.as_bytes())
        .deserialize()
        .collect::<Result<_, _>>()?)
}
