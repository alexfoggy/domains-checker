use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    if !tx.schema().has_table("job_batch_jobs").await? {
        tx.schema()
            .create("job_batch_jobs", |table| {
                table.string("batch_id").length(36);
                table.string("job_id").length(36);
                table.string("status").length(16);

                table.primary(["batch_id", "job_id"]);
            })
            .await?;
    }
    Ok(())
}
