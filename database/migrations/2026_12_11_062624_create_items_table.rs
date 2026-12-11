use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("items", |table| {
            table.id();
            table.foreign_id("list_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("quantity").nullable();
            table.string("note").nullable();
            table.foreign_id("added_by").references("users").cascade_on_delete();
            table.foreign_id("bought_by").nullable().references("users").null_on_delete();
            table.timestamp("bought_at").nullable();
            table.timestamps();

            table.index(["list_id"]);
        })
        .await
}
