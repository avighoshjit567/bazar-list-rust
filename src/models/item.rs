use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{List, User};

#[model]
pub struct Item {
    pub id: u64,
    pub list_id: u64,
    pub name: String,
    pub quantity: Option<String>,
    pub note: Option<String>,
    pub added_by: u64,
    pub bought_by: Option<u64>,
    pub bought_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub list: BelongsTo<List>,
    #[belongs_to(foreign_key = "added_by")]
    pub adder: BelongsTo<User>,
    #[belongs_to(foreign_key = "bought_by")]
    pub buyer: BelongsTo<Option<User>>,
}

#[factory(Item)]
pub struct ItemFactory;

impl ItemFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Item> {
        create!(Item {
            list: List::factory(),
            name: fake.word(),
            adder: User::factory(),
        })
    }
}
