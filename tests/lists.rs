use app::models::{List, ListMember, User};
use laravel::model::{create, joined};
use laravel::testing::prelude::*;

async fn list_with_member(name: &str, member: &User) -> laravel::Result<List> {
    create!(List::factory() { name })
        .has(
            List::members,
            (
                member,
                joined!(ListMember {
                    joined_at: laravel::now()
                }),
            ),
        )
        .await
}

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

    list_with_member("Flat 3B", &me).await?;
    list_with_member("Their family", &someone_else).await?;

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
