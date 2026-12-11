use app::models::{List, User};
use laravel::model::create;
use laravel::testing::prelude::*;

fn join_url(list: &List) -> String {
    format!("/join/{}", list.join_token)
}

#[laravel::test]
async fn opening_the_share_link_adds_me_to_the_list(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let list = create!(List::factory() { name: "Flat 3B" }).await?;

    app.get(join_url(&list))
        .acting_as(&me)
        .await
        .assert_redirect_to(format!("/lists/{}", list.id));

    app.assert_database_has("list_members", json!({ "list_id": list.id, "user_id": me.id }))
        .await;

    app.get(format!("/lists/{}", list.id)).acting_as(&me).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn opening_the_share_link_again_changes_nothing(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let list = List::factory().with_member(&me).create().await?;

    app.get(join_url(&list))
        .acting_as(&me)
        .await
        .assert_redirect_to(format!("/lists/{}", list.id));

    app.assert_database_count("list_members", 1).await;

    Ok(())
}

#[laravel::test]
async fn a_wrong_token_joins_nothing(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    List::factory().create().await?;

    app.get("/join/not-a-real-token")
        .acting_as(&me)
        .await
        .assert_not_found();

    app.assert_database_empty("list_members").await;

    Ok(())
}

#[laravel::test]
async fn guests_log_in_first_and_then_land_on_the_share_link(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let list = List::factory().create().await?;

    let sent_to_login = app.get(join_url(&list)).await;
    sent_to_login.assert_redirect_to("/login");

    app.post("/login")
        .with_cookies_from(&sent_to_login)
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to(join_url(&list));

    app.assert_database_empty("list_members").await;

    Ok(())
}

#[laravel::test]
async fn new_users_register_and_then_land_on_the_share_link(app: Application) -> laravel::Result<()> {
    let list = List::factory().create().await?;

    let sent_to_login = app.get(join_url(&list)).await;

    app.post("/register")
        .with_cookies_from(&sent_to_login)
        .form([
            ("name", "Rahim"),
            ("email", "rahim@example.com"),
            ("password", "secret-password"),
            ("password_confirmation", "secret-password"),
        ])
        .await
        .assert_redirect_to(join_url(&list));

    Ok(())
}

#[laravel::test]
async fn members_see_the_share_link_and_who_is_on_the_list(app: Application) -> laravel::Result<()> {
    let me = create!(User::factory() { name: "Avijit" }).await?;
    let friend = create!(User::factory() { name: "Rahim" }).await?;
    let list = List::factory().with_member(&me).with_member(&friend).create().await?;

    app.get(format!("/lists/{}", list.id))
        .acting_as(&me)
        .await
        .assert_inertia()
        .satisfies("join_url", |url: String| {
            url.ends_with(&format!("/join/{}", list.join_token))
        })
        .equals("members", json!(["Avijit", "Rahim"]));

    Ok(())
}
