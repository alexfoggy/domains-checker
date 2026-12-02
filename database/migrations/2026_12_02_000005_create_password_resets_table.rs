use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    if !tx.schema().has_table("password_resets").await? {
        tx.schema()
            .create("password_resets", |table| {
                table.string("email").primary();
                table.string("token");
                table.timestamp("created_at").nullable();
            })
            .await?;
    }
    Ok(())
}
