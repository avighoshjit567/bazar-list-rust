use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("list_members", |table| {
            table.foreign_id("list_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.timestamp("joined_at");

            table.unique(["list_id", "user_id"]);
            table.index(["user_id"]);
        })
        .await
}
