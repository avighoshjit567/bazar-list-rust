use laravel::model::{BelongsTo, BelongsToMany, Faker, HasMany, IntoCreate, create, factory, join_row, model};
use laravel::str;
use laravel::time::Timestamp;

use crate::models::{Item, User};

#[model]
pub struct List {
    pub id: u64,
    pub name: String,
    pub owner_id: u64,
    pub join_token: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub owner: BelongsTo<User>,
    #[belongs_to_many]
    pub members: BelongsToMany<User, ListMember>,
    #[has_many]
    pub items: HasMany<Item>,
}

impl List {
    pub fn new_join_token() -> String {
        str::random(32)
    }
}

#[join_row(table = "list_members")]
pub struct ListMember {
    pub joined_at: Timestamp,
}

#[factory(List)]
pub struct ListFactory;

impl ListFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<List> {
        create!(List {
            name: fake.words(2),
            owner: User::factory(),
            join_token: List::new_join_token(),
        })
    }
}
