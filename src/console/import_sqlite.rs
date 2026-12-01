use laravel::config::database::ConnectionConfig;
use laravel::console::{Console, command};
use laravel::db::sqlx::AssertSqlSafe;
use laravel::db::{self, AnyRow, Value, Values};

const TABLES: [&str; 9] = [
    "colors",
    "mcodes",
    "paint_codes",
    "interior_codes",
    "export_destinations",
    "vins",
    "model_engine_gearboxes",
    "engine_codes",
    "gearbox_codes",
];

/// Copy the VIN decoder data tables from a SQLite file into the default database.
#[command("vin:import-sqlite")]
async fn import_sqlite(
    /// Path to the SQLite database file.
    path: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    if !std::path::Path::new(&path).is_file() {
        console.error(format!("SQLite file not found: {path}"));

        return Ok(1);
    }

    let mut populated = Vec::new();
    for table in TABLES {
        if db::table(table).exists().await? {
            populated.push(table);
        }
    }

    if !populated.is_empty() {
        console.error(format!(
            "Target tables already contain data: {}. Run migrate:fresh first.",
            populated.join(", ")
        ));

        return Ok(1);
    }

    let source = db::manager().connect(ConnectionConfig::new(format!("sqlite://{path}?mode=ro")))?;

    let counts = db::transaction(async |_| {
        let mut counts = Vec::new();

        for table in TABLES {
            // Table names come from TABLES, never from input...
            let rows = source
                .query(AssertSqlSafe(format!("select * from \"{table}\"")))
                .select()
                .await?;
            let rows: Vec<Values> = rows.iter().map(values).collect::<laravel::Result<_>>()?;

            for chunk in rows.chunks(200) {
                db::table(table).insert(chunk.to_vec()).await?;
            }

            counts.push((table, rows.len()));
        }

        Ok(counts)
    })
    .await?;

    for (table, count) in counts {
        console.line(format!("{table:<24} {count} rows"));
    }

    console.info("Import complete.");

    Ok(0)
}

fn values(row: &AnyRow) -> laravel::Result<Values> {
    row.column_names()
        .into_iter()
        .try_fold(Values::new(), |values, column| {
            let value = match row.try_get::<Option<i64>>(column) {
                Ok(integer) => Value::BigInteger(integer),
                Err(_) => Value::Text(row.try_get::<Option<String>>(column)?.map(Into::into)),
            };

            Ok(values.set(column, value))
        })
}
