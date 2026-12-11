use app::models::{Item, List, User};
use laravel::model::create;
use laravel::testing::prelude::*;

fn bought_url(list: &List, item: &Item) -> String {
    format!("/lists/{}/items/{}/bought", list.id, item.id)
}

#[laravel::test]
async fn members_can_tick_an_item_as_bought(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let list = List::factory().with_member(&me).create().await?;
    let item = create!(Item::factory() { list: &list, adder: &me, name: "Rice" }).await?;

    app.post(bought_url(&list, &item))
        .acting_as(&me)
        .await
        .assert_redirect_to(format!("/lists/{}", list.id));

    let item = Item::find_or_fail(item.id).await?;
    assert_eq!(item.bought_by, Some(me.id));
    assert!(item.bought_at.is_some());

    app.get(format!("/lists/{}", list.id))
        .acting_as(&me)
        .await
        .assert_inertia()
        .has_count("items", 0)
        .has_count("bought", 1)
        .first("bought", |item| {
            item.equals("name", "Rice")
                .equals("bought_by", me.name.as_str())
                .has("bought_at")
                .etc()
        });

    Ok(())
}

#[laravel::test]
async fn the_first_member_to_tick_an_item_stays_its_buyer(app: Application) -> laravel::Result<()> {
    let first = User::factory().create().await?;
    let second = User::factory().create().await?;
    let list = List::factory()
        .with_member(&first)
        .with_member(&second)
        .create()
        .await?;
    let item = create!(Item::factory() { list: &list, adder: &first }).await?;

    app.post(bought_url(&list, &item))
        .acting_as(&first)
        .await
        .assert_redirect();
    app.post(bought_url(&list, &item))
        .acting_as(&second)
        .await
        .assert_redirect();

    assert_eq!(Item::find_or_fail(item.id).await?.bought_by, Some(first.id));

    Ok(())
}

#[laravel::test]
async fn members_can_untick_an_item(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let list = List::factory().with_member(&me).create().await?;
    let item = create!(Item::factory() { list: &list, adder: &me, buyer: &me, bought_at: laravel::now() }).await?;

    app.delete(bought_url(&list, &item))
        .acting_as(&me)
        .await
        .assert_redirect_to(format!("/lists/{}", list.id));

    let item = Item::find_or_fail(item.id).await?;
    assert_eq!(item.bought_by, None);
    assert_eq!(item.bought_at, None);

    Ok(())
}

#[laravel::test]
async fn clearing_removes_only_this_lists_bought_items(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let list = List::factory().with_member(&me).create().await?;
    let other_list = List::factory().with_member(&me).create().await?;

    let bought = create!(Item::factory() { list: &list, adder: &me, buyer: &me, bought_at: laravel::now() }).await?;
    let still_needed = create!(Item::factory() { list: &list, adder: &me }).await?;
    let bought_elsewhere =
        create!(Item::factory() { list: &other_list, adder: &me, buyer: &me, bought_at: laravel::now() }).await?;

    let cleared = app
        .delete(format!("/lists/{}/bought-items", list.id))
        .acting_as(&me)
        .await;
    cleared.assert_redirect_to(format!("/lists/{}", list.id));

    app.get(format!("/lists/{}", list.id))
        .acting_as(&me)
        .with_cookies_from(&cleared)
        .await
        .assert_inertia()
        .flash("toast", "Removed 1 bought item.");

    app.assert_model_missing(&bought).await;
    app.assert_model_exists(&still_needed).await;
    app.assert_model_exists(&bought_elsewhere).await;

    Ok(())
}

#[laravel::test]
async fn only_members_can_tick_untick_or_clear(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let list = List::factory().with_member(&owner).create().await?;
    let to_buy = create!(Item::factory() { list: &list, adder: &owner }).await?;
    let bought =
        create!(Item::factory() { list: &list, adder: &owner, buyer: &owner, bought_at: laravel::now() }).await?;
    let clear_url = format!("/lists/{}/bought-items", list.id);

    app.post(bought_url(&list, &to_buy)).await.assert_redirect_to("/login");
    app.delete(bought_url(&list, &bought))
        .await
        .assert_redirect_to("/login");
    app.delete(&clear_url).await.assert_redirect_to("/login");

    app.post(bought_url(&list, &to_buy))
        .acting_as(&outsider)
        .await
        .assert_not_found();
    app.delete(bought_url(&list, &bought))
        .acting_as(&outsider)
        .await
        .assert_not_found();
    app.delete(&clear_url).acting_as(&outsider).await.assert_not_found();

    assert_eq!(Item::find_or_fail(to_buy.id).await?.bought_by, None);
    assert_eq!(Item::find_or_fail(bought.id).await?.bought_by, Some(owner.id));

    Ok(())
}

#[laravel::test]
async fn an_item_cannot_be_reached_through_another_list(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let my_list = List::factory().with_member(&me).create().await?;
    let their_list = List::factory().create().await?;
    let their_item = create!(Item::factory() { list: &their_list }).await?;

    app.post(bought_url(&my_list, &their_item))
        .acting_as(&me)
        .await
        .assert_not_found();

    assert_eq!(Item::find_or_fail(their_item.id).await?.bought_by, None);

    Ok(())
}
