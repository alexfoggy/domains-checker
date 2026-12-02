use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    if !tx.schema().has_table("failed_jobs").await? {
        tx.schema()
            .create("failed_jobs", |table| {
                table.id();
                table.string("job_id").length(36).unique();
                table.string("connection");
                table.string("queue");
                table.long_text("payload");
                table.long_text("error");
                table.timestamp("failed_at");

                table.index(["connection", "queue", "failed_at"]);
            })
            .await?;
    }
    Ok(())
}
