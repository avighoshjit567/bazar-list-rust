pub mod bought;

use laravel::broadcast;
use laravel::model::create;
use laravel::prelude::*;

use crate::events::ListChanged;
use crate::http::handlers::lists;
use crate::models::{Item, List, ListPolicy, User};

#[laravel::input(fills = Item)]
#[validate(authorize(ListPolicy::update, route("list")))]
pub struct NewItem {
    #[validate(required, max_length(100), label = "item name")]
    pub name: String,
    #[validate(max_length(30))]
    pub quantity: Option<String>,
    #[validate(max_length(200))]
    pub note: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    list: List,
    Valid(input): Valid<NewItem>,
) -> laravel::Result<Redirect> {
    create!(Item {
        list: &list,
        adder: &user,
        ..input
    })
    .await?;

    broadcast::event(ListChanged { list_id: list.id }).to_others().await?;

    Ok(redirect!(lists::show, &list))
}
