use laravel::broadcast;
use laravel::model::update;
use laravel::prelude::*;

use crate::events::ListChanged;
use crate::http::handlers::lists;
use crate::models::{Item, List, ListPolicy, User};

pub async fn store(user: Authenticated<User>, list: List, item: Item) -> laravel::Result<Redirect> {
    user.authorize(ListPolicy::update, &list).await?;

    // Only an unbought item is updated, so the first member to tick it stays its buyer...
    update!(list.items().filter(Item::id.eq(item.id) & Item::bought_at.is_null()) {
        buyer: &*user,
        bought_at: laravel::now(),
    })
    .await?;

    broadcast::event(ListChanged { list_id: list.id }).to_others().await?;

    Ok(redirect!(lists::show, &list))
}

pub async fn destroy(user: Authenticated<User>, list: List, mut item: Item) -> laravel::Result<Redirect> {
    user.authorize(ListPolicy::update, &list).await?;

    update!(item {
        bought_by: None,
        bought_at: None,
    })
    .await?;

    broadcast::event(ListChanged { list_id: list.id }).to_others().await?;

    Ok(redirect!(lists::show, &list))
}
