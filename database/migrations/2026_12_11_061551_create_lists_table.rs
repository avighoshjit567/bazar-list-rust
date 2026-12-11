use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("lists", |table| {
            table.id();
            table.string("name");
            table.foreign_id("owner_id").references("users").cascade_on_delete();
            table.string("join_token").length(64).unique();
            table.timestamps();
        })
        .await
}
