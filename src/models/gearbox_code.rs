use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct GearboxCode {
    pub id: i64,
    pub gearbox_code: i64,
    pub gearbox_description: String,
    pub m_codes: Option<String>,
    pub years: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
