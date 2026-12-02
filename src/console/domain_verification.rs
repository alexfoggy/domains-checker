use laravel::console::command;

use crate::models::DomainToCheck;

/// Delete entries that are not domain names.
#[command("domains:verify")]
async fn verify() -> laravel::Result<()> {
    let domains = DomainToCheck::query().get().await?;
    for domain in domains {
        if domain.domain.trim().split('.').count() < 2 {
            domain.delete().await?;
        }
    }
    Ok(())
}
