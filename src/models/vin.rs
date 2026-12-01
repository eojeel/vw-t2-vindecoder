use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct Vin {
    pub id: i64,
    pub chassis_number: String,
    pub mcode_1: Option<String>,
    pub mcode_2: String,
    pub paint_interior: String,
    pub model_year: String,
    pub production_plan: String,
    pub export_destination: String,
    pub body_engine_model: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl Vin {
    /// The chassis number as it appears in a VIN's URL, without spaces ("12345678").
    pub fn slug(&self) -> String {
        self.chassis_number.replace(' ', "")
    }

    /// Turn a chassis number from a URL ("12345678") back into its stored format ("12 345 678").
    pub fn chassis_number_from_slug(slug: &str) -> String {
        let part = |start: usize, end: usize| slug.get(start.min(slug.len())..end.min(slug.len())).unwrap_or_default();

        format!("{} {} {}", part(0, 2), part(2, 5), part(5, 8))
    }
}

#[factory(Vin)]
pub struct VinFactory;

impl VinFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Vin> {
        create!(Vin {
            chassis_number: format!(
                "{:02} {:03} {:03}",
                fake.number(0..=99_u32),
                fake.number(0..=999_u32),
                fake.number(0..=999_u32),
            ),
            mcode_1: Some(codes(fake, 5)),
            mcode_2: codes(fake, 4),
            paint_interior: format!(
                "{}{}{}{}{:02}",
                letter(fake),
                fake.number(0..=9_u32),
                letter(fake),
                fake.number(0..=9_u32),
                fake.number(0..=99_u32),
            ),
            model_year: format!("{:02} {}", fake.number(0..=99_u32), fake.number(0..=9_u32)),
            production_plan: format!("{:04}", fake.number(1000..=9999_u32)),
            export_destination: format!("{:02}", fake.number(10..=99_u32)),
            body_engine_model: format!("{:04} {:02}", fake.number(0..=9999_u32), fake.number(0..=99_u32)),
        })
    }
}

fn codes(fake: &mut Faker, count: usize) -> String {
    (0..count)
        .map(|_| fake.alphanumeric(3).to_uppercase())
        .collect::<Vec<_>>()
        .join(" ")
}

fn letter(fake: &mut Faker) -> char {
    *fake.pick(&['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'J', 'K', 'L', 'M'])
}
