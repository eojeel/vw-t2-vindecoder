use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Mcode {
    pub id: i64,
    pub code: i64,
    pub description: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl Mcode {
    /// The option codes for a space separated list of M-codes.
    pub async fn for_codes(codes: Option<&str>) -> laravel::Result<Vec<Self>> {
        // The code column is an integer, so anything that isn't a number can't match...
        let codes: Vec<i64> = codes
            .unwrap_or_default()
            .split(' ')
            .filter(|code| !code.is_empty() && code.bytes().all(|byte| byte.is_ascii_digit()))
            .filter_map(|code| code.parse().ok())
            .collect();

        Self::query().filter(Self::code.is_in(codes)).get().await
    }
}
