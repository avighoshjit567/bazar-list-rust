pub mod bought_items;
pub mod items;

use std::cmp::Reverse;

use laravel::db;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::json;

use crate::http::handlers::joins;
use crate::models::{Item, List, ListPolicy, User};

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
    bought_by: Option<String>,
    bought_at: Option<Timestamp>,
}

impl From<Item> for ItemRow {
    fn from(item: Item) -> Self {
        Self {
            id: item.id,
            added_by: item.adder.name.clone(),
            bought_by: item.buyer.as_ref().map(|buyer| buyer.name.clone()),
            bought_at: item.bought_at,
            name: item.name,
            quantity: item.quantity,
            note: item.note,
        }
    }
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

    let (mut bought, to_buy): (Vec<Item>, Vec<Item>) = list
        .items()
        .with((Item::adder, Item::buyer))
        .order_by(Item::id.desc())
        .get()
        .await?
        .into_iter()
        .partition(|item| item.bought_at.is_some());

    bought.sort_by_key(|item| Reverse(item.bought_at));

    let members: Vec<String> = list
        .members()
        .query()
        .order_by(User::name)
        .get()
        .await?
        .into_iter()
        .map(|member| member.name)
        .collect();

    head::merge(Head::new().title(&list.name));

    Ok(inertia::render(
        "Lists/Show",
        props! {
            list => json!({ "id": list.id, "name": list.name }),
            items => to_buy.into_iter().map(ItemRow::from).collect::<Vec<_>>(),
            bought => bought.into_iter().map(ItemRow::from).collect::<Vec<_>>(),
            members,
            join_url => route!(joins::store, &list)?,
        },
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

        list.add_member(&user).await
    })
    .await?;

    Ok(redirect!(index))
}
