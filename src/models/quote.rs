use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::{Timestamp, civil::Date};

#[model]
pub struct Quote {
    pub id: u64,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Quote {
    /// Picks the same quote for everyone on a given day, moving to another one the next day.
    pub async fn of_the_day(date: Date) -> laravel::Result<Option<Quote>> {
        let count = Quote::query().count().await?;

        if count == 0 {
            return Ok(None);
        }

        Quote::query()
            .order_by(Quote::id.asc())
            .offset(fnv1a(&date.to_string()) % count)
            .first()
            .await
    }
}

// Std's hasher may change between Rust releases; this one keeps a day's pick stable across deploys...
fn fnv1a(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

#[factory(Quote)]
pub struct QuoteFactory;

impl QuoteFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Quote> {
        create!(Quote { body: fake.sentence() })
    }
}
