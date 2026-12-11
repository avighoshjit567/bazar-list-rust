use laravel::broadcast;
use laravel::inertia;
use laravel::prelude::*;

use crate::events::ListChanged;
use crate::http::handlers::lists;
use crate::models::{Item, List, ListPolicy, User};

pub async fn destroy(user: Authenticated<User>, list: List) -> laravel::Result<Redirect> {
    user.authorize(ListPolicy::update, &list).await?;

    let removed = list.items().filter(Item::bought_at.is_not_null()).delete().await?;

    if removed > 0 {
        broadcast::event(ListChanged { list_id: list.id }).to_others().await?;

        inertia::flash(
            "toast",
            format!(
                "Removed {removed} bought {}.",
                if removed == 1 { "item" } else { "items" }
            ),
        )?;
    }

    Ok(redirect!(lists::show, &list))
}
