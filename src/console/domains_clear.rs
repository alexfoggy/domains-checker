use std::collections::HashMap;

use laravel::console::{Console, command};

use crate::models::DomainToCheck;

/// Remove the last duplicate in each trimmed domain group, matching the PHP command.
#[command("domains:clear")]
async fn clear(console: &mut Console) -> laravel::Result<()> {
    let domains = DomainToCheck::query().order_by(DomainToCheck::id).get().await?;
    let mut groups: HashMap<String, (usize, i64)> = HashMap::new();

    for domain in domains {
        let key = domain.domain.trim().to_owned();
        let group = groups.entry(key).or_insert((0, domain.id));
        group.0 += 1;
        group.1 = domain.id;
    }

    for (name, (count, last_id)) in groups {
        if count > 1 {
            console.info(format!("Removing duplicate domain: {name}"));
            DomainToCheck::query()
                .filter(DomainToCheck::id.eq(last_id))
                .delete()
                .await?;
        }
    }

    Ok(())
}
