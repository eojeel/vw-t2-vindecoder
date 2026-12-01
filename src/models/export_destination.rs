use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct ExportDestination {
    pub id: i64,
    pub code: String,
    pub export: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl ExportDestination {
    /// A readable "CODE - Destination" label for an export code, or an empty string when it is unknown.
    pub async fn label(code: &str) -> laravel::Result<String> {
        let destination = Self::first_where(Self::code.eq(code)).await?;

        Ok(destination
            .map(|destination| format!("{} - {}", destination.code, destination.export.replace('_', " ")))
            .unwrap_or_default())
    }
}
