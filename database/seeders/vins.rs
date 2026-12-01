use std::collections::HashSet;

use laravel::db::{self, seeder, values};
use serde::Deserialize;

use super::records;

#[derive(Deserialize)]
struct MPlate {
    production_date_code: String,
    chassis_number_short: String,
    m_codes_1: Option<String>,
    m_codes_2: String,
    paint_and_interior_code: String,
    production_planned: String,
    export_destination_code: String,
    model_code: String,
    aggregate_code: String,
}

/// Seed the M-plates collected from owners, skipping plates without a lettered paint code.
#[seeder]
pub async fn vins() -> laravel::Result<()> {
    let mut seen = HashSet::new();

    let rows: Vec<_> = records::<MPlate>(include_str!("data/mplates.csv"))?
        .into_iter()
        .filter(|plate| plate.paint_and_interior_code.starts_with(|c: char| !c.is_ascii_digit()))
        .filter(|plate| seen.insert(chassis_number(&plate.chassis_number_short)))
        .map(|plate| {
            let (week, day) = plate
                .production_date_code
                .split_at(plate.production_date_code.len().min(2));

            values! {
                chassis_number: chassis_number(&plate.chassis_number_short),
                mcode_1: plate.m_codes_1,
                mcode_2: plate.m_codes_2,
                paint_interior: plate.paint_and_interior_code,
                model_year: format!("{week} {day}"),
                production_plan: plate.production_planned,
                export_destination: plate.export_destination_code,
                body_engine_model: format!("{} {}", plate.model_code, plate.aggregate_code),
            }
        })
        .collect();

    db::table("vins").insert(rows).await?;

    Ok(())
}

fn chassis_number(short: &str) -> String {
    let short = short.replace(' ', "");
    let part = |start: usize, end: usize| {
        short
            .get(start.min(short.len())..end.min(short.len()))
            .unwrap_or_default()
    };

    format!("{} {} {}", part(0, 2), part(2, 5), part(5, short.len()))
}
