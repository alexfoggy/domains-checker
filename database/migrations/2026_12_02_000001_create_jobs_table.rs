use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    if !tx.schema().has_table("jobs").await? {
        tx.schema()
            .create("jobs", |table| {
                table.id();
                table.string("queue").index();
                table.long_text("payload");
                table.integer("attempts").default(0);
                table.timestamp("reserved_at").nullable();
                table.timestamp("available_at");
                table.timestamp("created_at");
            })
            .await?;
    }
    Ok(())
}
