use laravel::db;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, joined};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{List, ListMember, User};

#[laravel::input(fills = List)]
#[validate(authenticated)]
pub struct NewList {
    #[validate(required, max_length(60))]
    pub name: String,
}

#[derive(Serialize)]
struct ListSummary {
    id: u64,
    name: String,
    is_owner: bool,
    members_count: u64,
}

#[laravel::auth::page(home)]
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let lists: Vec<ListSummary> = user
        .lists()
        .query()
        .with_count(List::members)
        .order_by(List::name)
        .get()
        .await?
        .into_iter()
        .map(|list| ListSummary {
            id: list.id,
            is_owner: list.owner_id == user.id,
            members_count: list.members.count(),
            name: list.name,
        })
        .collect();

    head::merge(Head::new().title("My lists"));

    Ok(inertia::render("Lists/Index", props! { lists }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewList>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let list = create!(List {
            owner: &user,
            join_token: List::new_join_token(),
            ..input
        })
        .await?;

        list.members()
            .attach((
                &user,
                joined!(ListMember {
                    joined_at: laravel::now()
                }),
            ))
            .await
    })
    .await?;

    Ok(redirect!(index))
}
