use laravel::db;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct Color {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub hex_code: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl Color {
    pub async fn for_code(code: &str) -> laravel::Result<Option<Self>> {
        Self::first_where(Self::code.eq(code)).await
    }

    pub async fn random() -> laravel::Result<Option<Self>> {
        Self::query().order_by(db::random()).first().await
    }
}

#[factory(Color)]
pub struct ColorFactory;

impl ColorFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Color> {
        create!(Color {
            code: fake.unique().alphanumeric(4).to_uppercase(),
            name: fake.word(),
            hex_code: format!("#{:06x}", fake.number(0..=0xFF_FFFF_u32)),
        })
    }
}
