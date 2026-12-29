use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("items", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("category").default("Umum");
            table.integer("quantity").default("1");
            table.string("location").default("Rumah");
            table.text("notes").nullable();
            table.timestamps();
        })
        .await
}
