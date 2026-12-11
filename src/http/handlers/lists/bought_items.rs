use laravel::broadcast;
use laravel::prelude::*;

use crate::events::ListChanged;
use crate::http::handlers::lists;
use crate::models::{Item, List, ListPolicy, User};

pub async fn destroy(user: Authenticated<User>, list: List) -> laravel::Result<Redirect> {
    user.authorize(ListPolicy::update, &list).await?;

    list.items().filter(Item::bought_at.is_not_null()).delete().await?;

    broadcast::event(ListChanged { list_id: list.id }).to_others().await?;

    Ok(redirect!(lists::show, &list))
}
