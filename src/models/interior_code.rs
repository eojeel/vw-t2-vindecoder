use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct InteriorCode {
    pub id: i64,
    pub code: String,
    pub material: Option<String>,
    pub german_name: Option<String>,
    pub english_name: Option<String>,
    pub remarks: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl InteriorCode {
    /// The interior details for a paint / interior code, where the interior is everything after the paint.
    pub async fn for_code(code: &str) -> laravel::Result<Vec<Self>> {
        let interior: String = code.chars().skip(4).take(6).collect();

        Self::query().filter(Self::code.eq(interior)).get().await
    }
}
