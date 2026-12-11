pub mod items;

use laravel::db;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, joined};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::json;

use crate::models::{Item, List, ListMember, ListPolicy, User};

#[laravel::input(fills = List)]
#[validate(authenticated)]
pub struct NewList {
    #[validate(required, max_length(60), label = "list name")]
    pub name: String,
}

#[derive(Serialize)]
struct ListSummary {
    id: u64,
    name: String,
    is_owner: bool,
    members_count: u64,
}

#[derive(Serialize)]
struct ItemRow {
    id: u64,
    name: String,
    quantity: Option<String>,
    note: Option<String>,
    added_by: String,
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

pub async fn show(user: Authenticated<User>, list: List) -> laravel::Result<Page> {
    user.authorize(ListPolicy::view, &list).await?;

    let items: Vec<ItemRow> = list
        .items()
        .with(Item::adder)
        .order_by(Item::id.desc())
        .get()
        .await?
        .into_iter()
        .map(|item| ItemRow {
            id: item.id,
            added_by: item.adder.name.clone(),
            name: item.name,
            quantity: item.quantity,
            note: item.note,
        })
        .collect();

    head::merge(Head::new().title(&list.name));

    Ok(inertia::render(
        "Lists/Show",
        props! { list => json!({ "id": list.id, "name": list.name }), items },
    ))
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
