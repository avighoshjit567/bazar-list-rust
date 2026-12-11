use app::events::ListChanged;
use app::models::{Item, List, User};
use laravel::broadcast;
use laravel::model::create;
use laravel::testing::prelude::*;

fn subscription(list: &List) -> [(&'static str, String); 2] {
    [
        ("socket_id", "1234.5678".to_string()),
        ("channel_name", format!("private-lists.{}", list.id)),
    ]
}

// Tests drop broadcasts by default, and the authorization endpoint only answers for Reverb...
fn app_with_reverb() -> Application {
    app::testing::configure()
        .with_envs([
            ("BROADCAST_CONNECTION", "reverb"),
            ("REVERB_APP_ID", "test-app"),
            ("REVERB_APP_KEY", "test-key"),
            ("REVERB_APP_SECRET", "test-secret"),
        ])
        .create()
}

#[laravel::test(app = app_with_reverb)]
async fn members_may_listen_to_their_lists_channel(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let list = List::factory().with_member(&me).create().await?;

    app.post("/broadcasting/auth")
        .acting_as(&me)
        .form(subscription(&list))
        .await
        .assert_ok()
        .assert_json_structure(json!(["auth"]));

    Ok(())
}

#[laravel::test(app = app_with_reverb)]
async fn outsiders_and_guests_may_not_listen_to_a_lists_channel(app: Application) -> laravel::Result<()> {
    let outsider = User::factory().create().await?;
    let list = List::factory().create().await?;

    app.post("/broadcasting/auth")
        .acting_as(&outsider)
        .form(subscription(&list))
        .await
        .assert_forbidden();
    app.post("/broadcasting/auth")
        .form(subscription(&list))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn every_change_to_a_list_is_broadcast_on_its_channel(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let friend = User::factory().create().await?;
    let list = List::factory().with_member(&me).create().await?;
    let item = create!(Item::factory() { list: &list, adder: &me }).await?;
    let channel = format!("private-lists.{}", list.id);
    let item_url = format!("/lists/{}/items/{}/bought", list.id, item.id);

    let broadcasts = broadcast::fake();

    app.post(format!("/lists/{}/items", list.id))
        .acting_as(&me)
        .form([("name", "Rice")])
        .await
        .assert_redirect();
    app.post(&item_url).acting_as(&me).await.assert_redirect();
    app.delete(&item_url).acting_as(&me).await.assert_redirect();
    app.post(&item_url).acting_as(&me).await.assert_redirect();
    app.delete(format!("/lists/{}/bought-items", list.id))
        .acting_as(&me)
        .await
        .assert_redirect();
    app.get(format!("/join/{}", list.join_token))
        .acting_as(&friend)
        .await
        .assert_redirect();

    broadcasts.assert_broadcasted_times::<ListChanged>(6);
    broadcasts.assert_broadcasted_where::<ListChanged>(|event| event.channels == [channel.as_str()]);

    Ok(())
}

#[laravel::test]
async fn nothing_is_broadcast_when_nothing_changes(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let list = List::factory().with_member(&me).create().await?;

    let broadcasts = broadcast::fake();

    app.post(format!("/lists/{}/items", list.id))
        .acting_as(&me)
        .form([("name", "")])
        .await
        .assert_redirect();
    app.post(format!("/lists/{}/items", list.id))
        .acting_as(&outsider)
        .form([("name", "Rice")])
        .await
        .assert_not_found();
    app.get(format!("/join/{}", list.join_token))
        .acting_as(&me)
        .await
        .assert_redirect();
    app.delete(format!("/lists/{}/bought-items", list.id))
        .acting_as(&me)
        .await
        .assert_redirect();

    broadcasts.assert_nothing_broadcasted();

    Ok(())
}
