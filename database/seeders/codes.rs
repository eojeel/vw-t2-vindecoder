use laravel::db::{self, Values, seeder, values};
use serde::Deserialize;

use super::records;

#[seeder]
pub async fn colors() -> laravel::Result<()> {
    #[derive(Deserialize)]
    struct Row {
        code: String,
        name: String,
        hex_code: String,
    }

    insert("colors", include_str!("data/colors.csv"), |row: Row| {
        values! { code: row.code, name: row.name, hex_code: row.hex_code }
    })
    .await
}

#[seeder]
pub async fn mcodes() -> laravel::Result<()> {
    #[derive(Deserialize)]
    struct Row {
        code: i64,
        description: String,
    }

    insert("mcodes", include_str!("data/mcodes.csv"), |row: Row| {
        values! { code: row.code, description: row.description }
    })
    .await
}

#[seeder]
pub async fn paint_codes() -> laravel::Result<()> {
    #[derive(Deserialize)]
    struct Row {
        plate_code: String,
        color_code: Option<String>,
        german_name: Option<String>,
        english_name: Option<String>,
        remarks: Option<String>,
    }

    insert("paint_codes", include_str!("data/paint_codes.csv"), |row: Row| {
        values! {
            plate_code: row.plate_code,
            color_code: row.color_code,
            german_name: row.german_name,
            english_name: row.english_name,
            remarks: row.remarks,
        }
    })
    .await
}

#[seeder]
pub async fn interior_codes() -> laravel::Result<()> {
    #[derive(Deserialize)]
    struct Row {
        code: String,
        material: Option<String>,
        german_name: Option<String>,
        english_name: Option<String>,
        remarks: Option<String>,
    }

    insert("interior_codes", include_str!("data/interior_codes.csv"), |row: Row| {
        values! {
            code: row.code,
            material: row.material,
            german_name: row.german_name,
            english_name: row.english_name,
            remarks: row.remarks,
        }
    })
    .await
}

#[seeder]
pub async fn export_destinations() -> laravel::Result<()> {
    #[derive(Deserialize)]
    struct Row {
        code: String,
        export: String,
    }

    insert(
        "export_destinations",
        include_str!("data/export_destinations.csv"),
        |row: Row| {
            values! { code: row.code, export: row.export }
        },
    )
    .await
}

#[seeder]
pub async fn model_engine_gearboxes() -> laravel::Result<()> {
    #[derive(Deserialize)]
    struct Row {
        model_id: i64,
        sale_code: i64,
        model_description: String,
        engine_spec: String,
        transmission_type: String,
        engine_code: Option<i64>,
        gearbox_code: Option<i64>,
        extras: Option<i64>,
    }

    insert(
        "model_engine_gearboxes",
        include_str!("data/model_engine_gearboxes.csv"),
        |row: Row| {
            values! {
                model_id: row.model_id,
                sale_code: row.sale_code,
                model_description: row.model_description,
                engine_spec: row.engine_spec,
                transmission_type: row.transmission_type,
                engine_code: row.engine_code,
                gearbox_code: row.gearbox_code,
                extras: row.extras,
            }
        },
    )
    .await
}

#[seeder]
pub async fn engine_codes() -> laravel::Result<()> {
    #[derive(Deserialize)]
    struct Row {
        engine_code: i64,
        engine_type: String,
        fuel_induction: String,
        m_codes: Option<String>,
        years: Option<String>,
    }

    insert("engine_codes", include_str!("data/engine_codes.csv"), |row: Row| {
        values! {
            engine_code: row.engine_code,
            engine_type: row.engine_type,
            fuel_induction: row.fuel_induction,
            m_codes: row.m_codes,
            years: row.years,
        }
    })
    .await
}

#[seeder]
pub async fn gearbox_codes() -> laravel::Result<()> {
    #[derive(Deserialize)]
    struct Row {
        gearbox_code: i64,
        gearbox_description: String,
        m_codes: Option<String>,
        years: Option<String>,
    }

    insert("gearbox_codes", include_str!("data/gearbox_codes.csv"), |row: Row| {
        values! {
            gearbox_code: row.gearbox_code,
            gearbox_description: row.gearbox_description,
            m_codes: row.m_codes,
            years: row.years,
        }
    })
    .await
}

async fn insert<T: serde::de::DeserializeOwned>(
    table: &str,
    csv: &str,
    row: impl Fn(T) -> Values,
) -> laravel::Result<()> {
    let rows: Vec<Values> = records(csv)?.into_iter().map(row).collect();

    db::table(table).insert(rows).await?;

    Ok(())
}
