use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, BelongsToMany, Faker, HasMany, IntoCreate, create, factory, join_row, joined, model};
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

    pub async fn has_member(&self, user: &User) -> laravel::Result<bool> {
        self.members().query().filter(User::id.eq(user.id)).exists().await
    }

    pub async fn add_member(&self, user: &User) -> laravel::Result<Membership> {
        if self.has_member(user).await? {
            return Ok(Membership::AlreadyMember);
        }

        self.members()
            .attach((
                user,
                joined!(ListMember {
                    joined_at: laravel::now()
                }),
            ))
            .await?;

        Ok(Membership::Joined)
    }
}

pub enum Membership {
    Joined,
    AlreadyMember,
}

pub struct ListPolicy;

#[policy]
impl ListPolicy {
    pub async fn view(user: &User, list: &List) -> laravel::Result<Access> {
        Self::members_only(user, list).await
    }

    pub async fn update(user: &User, list: &List) -> laravel::Result<Access> {
        Self::members_only(user, list).await
    }
}

impl ListPolicy {
    async fn members_only(user: &User, list: &List) -> laravel::Result<Access> {
        Ok(if list.has_member(user).await? {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        })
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

impl ListFactory {
    pub fn with_member(self, user: &User) -> Self {
        self.has(
            List::members,
            (
                user,
                joined!(ListMember {
                    joined_at: laravel::now()
                }),
            ),
        )
    }
}
