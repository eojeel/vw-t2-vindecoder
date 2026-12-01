use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct PaintCode {
    pub id: i64,
    pub plate_code: String,
    pub color_code: Option<String>,
    pub german_name: Option<String>,
    pub english_name: Option<String>,
    pub remarks: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl PaintCode {
    /// The paint details for a paint / interior code, where the paint is the first four characters.
    pub async fn for_code(code: &str) -> laravel::Result<Vec<Self>> {
        let plate_code: String = code.chars().take(4).collect();

        Self::query().filter(Self::plate_code.eq(plate_code)).get().await
    }
}
