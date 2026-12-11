use app::models::{List, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn members_can_add_an_item(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let list = List::factory().with_member(&me).create().await?;

    app.post(format!("/lists/{}/items", list.id))
        .acting_as(&me)
        .form([
            ("name", "Rice"),
            ("quantity", "5 kg"),
            ("note", "Miniket if they have it"),
        ])
        .await
        .assert_redirect_to(format!("/lists/{}", list.id));

    app.assert_database_has(
        "items",
        json!({
            "list_id": list.id,
            "name": "Rice",
            "quantity": "5 kg",
            "note": "Miniket if they have it",
            "added_by": me.id,
            "bought_by": null,
            "bought_at": null,
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn quantity_and_note_are_optional(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let list = List::factory().with_member(&me).create().await?;

    app.post(format!("/lists/{}/items", list.id))
        .acting_as(&me)
        .form([("name", "Eggs"), ("quantity", ""), ("note", "")])
        .await
        .assert_redirect();

    app.assert_database_has("items", json!({ "name": "Eggs", "quantity": null, "note": null }))
        .await;

    Ok(())
}

#[laravel::test]
async fn an_item_needs_a_name_and_fields_have_length_limits(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let list = List::factory().with_member(&me).create().await?;
    let page = format!("/lists/{}", list.id);
    let url = format!("/lists/{}/items", list.id);

    app.post(&url)
        .acting_as(&me)
        .from(&page)
        .form([("name", ""), ("quantity", "5 kg")])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    app.post(&url)
        .acting_as(&me)
        .from(&page)
        .form([
            ("name", "n".repeat(101).as_str()),
            ("quantity", "q".repeat(31).as_str()),
            ("note", "x".repeat(201).as_str()),
        ])
        .await
        .assert_redirect_back_with_errors(&["name", "quantity", "note"]);

    app.assert_database_empty("items").await;

    Ok(())
}

#[laravel::test]
async fn only_members_can_add_items(app: Application) -> laravel::Result<()> {
    let outsider = User::factory().create().await?;
    let list = List::factory().create().await?;
    let url = format!("/lists/{}/items", list.id);

    app.post(&url)
        .form([("name", "Rice")])
        .await
        .assert_redirect_to("/login");
    app.post(&url)
        .acting_as(&outsider)
        .form([("name", "Rice")])
        .await
        .assert_not_found();

    app.assert_database_empty("items").await;

    Ok(())
}
