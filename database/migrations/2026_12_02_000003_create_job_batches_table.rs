use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    if !tx.schema().has_table("job_batches").await? {
        tx.schema()
            .create("job_batches", |table| {
                table.string("id").length(36).primary();
                table.string("name").nullable();
                table.integer("total_jobs");
                table.integer("pending_jobs");
                table.integer("failed_jobs");
                table.long_text("options");
                table.timestamp("created_at");
                table.timestamp("cancelled_at").nullable();
                table.timestamp("finished_at").nullable();
            })
            .await?;
    }
    Ok(())
}
