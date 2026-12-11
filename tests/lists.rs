use app::models::{Item, List, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_see_or_create_lists(app: Application) {
    app.get("/").await.assert_redirect_to("/login");

    app.post("/lists")
        .form([("name", "Flat 3B")])
        .await
        .assert_redirect_to("/login");

    app.assert_database_empty("lists").await;
}

#[laravel::test]
async fn my_lists_shows_only_the_lists_i_belong_to(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let someone_else = User::factory().create().await?;

    create!(List::factory().with_member(&me) { name: "Flat 3B" }).await?;
    create!(List::factory().with_member(&someone_else) { name: "Their family" }).await?;

    app.get("/")
        .acting_as(&me)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Lists/Index")
        .has_count("lists", 1)
        .first("lists", |list| {
            list.equals("name", "Flat 3B")
                .equals("is_owner", false)
                .equals("members_count", 1)
                .etc()
        });

    Ok(())
}

#[laravel::test]
async fn creating_a_list_makes_me_its_owner_and_first_member(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;

    app.post("/lists")
        .acting_as(&me)
        .form([("name", "Flat 3B")])
        .await
        .assert_redirect_to("/");

    let list = List::first_where(List::name.eq("Flat 3B"))
        .await?
        .expect("the list was stored");

    assert_eq!(list.owner_id, me.id);
    assert_eq!(list.join_token.len(), 32);
    app.assert_database_has("list_members", json!({ "list_id": list.id, "user_id": me.id }))
        .await;

    app.get("/")
        .acting_as(&me)
        .await
        .assert_inertia()
        .first("lists", |list| {
            list.equals("name", "Flat 3B").equals("is_owner", true).etc()
        });

    Ok(())
}

#[laravel::test]
async fn a_list_needs_a_name_of_at_most_60_characters(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;

    app.post("/lists")
        .acting_as(&me)
        .from("/")
        .form([("name", "")])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    app.post("/lists")
        .acting_as(&me)
        .from("/")
        .form([("name", "x".repeat(61).as_str())])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    app.assert_database_empty("lists").await;

    Ok(())
}

#[laravel::test]
async fn members_see_a_lists_items_newest_first(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let list = create!(List::factory().with_member(&me) { name: "Flat 3B" }).await?;

    create!(Item::factory() { list: &list, adder: &me, name: "Rice", quantity: "5 kg" }).await?;
    create!(Item::factory() { list: &list, adder: &me, name: "Eggs", note: "The brown ones" }).await?;

    app.get(format!("/lists/{}", list.id))
        .acting_as(&me)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Lists/Show")
        .equals("list.name", "Flat 3B")
        .has_count("items", 2)
        .first("items", |item| {
            item.equals("name", "Eggs")
                .equals("quantity", json!(null))
                .equals("note", "The brown ones")
                .equals("added_by", me.name.as_str())
                .etc()
        });

    Ok(())
}

#[laravel::test]
async fn only_members_can_open_a_list(app: Application) -> laravel::Result<()> {
    let outsider = User::factory().create().await?;
    let list = List::factory().create().await?;
    let url = format!("/lists/{}", list.id);

    app.get(&url).await.assert_redirect_to("/login");
    app.get(&url).acting_as(&outsider).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn my_lists_counts_what_is_still_to_buy(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let list = List::factory().with_member(&me).create().await?;

    create!(Item::factory() { list: &list, adder: &me }).await?;
    create!(Item::factory() { list: &list, adder: &me }).await?;
    create!(Item::factory() { list: &list, adder: &me, buyer: &me, bought_at: laravel::now() }).await?;

    app.get("/")
        .acting_as(&me)
        .await
        .assert_inertia()
        .first("lists", |list| {
            list.equals("to_buy_count", 2).equals("members_count", 1).etc()
        });

    Ok(())
}
