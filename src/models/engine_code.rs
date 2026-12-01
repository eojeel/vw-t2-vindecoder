use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct EngineCode {
    pub id: i64,
    pub engine_code: i64,
    pub engine_type: String,
    pub fuel_induction: String,
    pub m_codes: Option<String>,
    pub years: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
