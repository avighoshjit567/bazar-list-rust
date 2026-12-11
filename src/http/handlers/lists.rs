pub mod bought_items;
pub mod items;

use laravel::db;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::json;

use crate::events::ListChanged;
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
    to_buy_count: u64,
}

#[derive(Serialize)]
struct ItemRow {
    id: u64,
    name: String,
    quantity: Option<String>,
    note: Option<String>,
    added_by: String,
    added_by_id: u64,
    bought_by: Option<String>,
    bought_by_id: Option<u64>,
    bought_at: Option<Timestamp>,
}

impl From<Item> for ItemRow {
    fn from(item: Item) -> Self {
        Self {
            id: item.id,
            added_by: item.adder.name.clone(),
            added_by_id: item.added_by,
            bought_by_id: item.bought_by,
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
        .with_count((
            List::members,
            List::items.query(|items| items.filter(Item::bought_at.is_null())),
        ))
        .order_by(List::name)
        .get()
        .await?
        .into_iter()
        .map(|list| ListSummary {
            id: list.id,
            is_owner: list.owner_id == user.id,
            members_count: list.members.count(),
            to_buy_count: list.items.count(),
            name: list.name,
        })
        .collect();

    head::merge(Head::new().title("My lists"));

    Ok(inertia::render("Lists/Index", props! { lists }))
}

pub async fn show(user: Authenticated<User>, list: List) -> laravel::Result<Page> {
    user.authorize(ListPolicy::view, &list).await?;

    let changed = ListChanged { list_id: list.id };
    let (first, second, third) = (list.clone(), list.clone(), list.clone());

    head::merge(Head::new().title(&list.name));

    Ok(inertia::render(
        "Lists/Show",
        props! {
            list => json!({ "id": list.id, "name": list.name }),
            join_url => route!(joins::store, &list)?,
            items => inertia::lazy(async move || to_buy(&first).await).live(inertia::on(&changed)?),
            bought => inertia::lazy(async move || bought(&second).await).live(inertia::on(&changed)?),
            members => inertia::lazy(async move || member_names(&third).await).live(inertia::on(&changed)?),
        },
    ))
}

async fn to_buy(list: &List) -> laravel::Result<Vec<ItemRow>> {
    let items = list
        .items()
        .filter(Item::bought_at.is_null())
        .with((Item::adder, Item::buyer))
        .order_by(Item::id.desc())
        .get()
        .await?;

    Ok(items.into_iter().map(ItemRow::from).collect())
}

async fn bought(list: &List) -> laravel::Result<Vec<ItemRow>> {
    let items = list
        .items()
        .filter(Item::bought_at.is_not_null())
        .with((Item::adder, Item::buyer))
        .order_by(Item::bought_at.desc())
        .get()
        .await?;

    Ok(items.into_iter().map(ItemRow::from).collect())
}

async fn member_names(list: &List) -> laravel::Result<Vec<String>> {
    let members = list.members().query().order_by(User::name).get().await?;

    Ok(members.into_iter().map(|member| member.name).collect())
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
