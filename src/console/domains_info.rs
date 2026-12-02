use laravel::console::{Console, command};
use laravel::model::create;

use crate::models::{AvailableDomain, Domain, DomainInfo, ParsedLink};

/// Update the summary information for each parsing domain.
#[command("domains:getInfo")]
async fn get_info(console: &mut Console) -> laravel::Result<()> {
    let domains = Domain::query().get().await?;

    for domain in domains {
        console.line(format!("string({}) \"{}\"", domain.domain.len(), domain.domain));
        let last_parsed = ParsedLink::query()
            .filter(ParsedLink::domain_id.eq(domain.id))
            .order_by(ParsedLink::created_at.desc())
            .first()
            .await?
            .and_then(|link| link.created_at);
        let free = AvailableDomain::query()
            .filter(AvailableDomain::domain_id.eq(domain.id) & AvailableDomain::status.eq(1))
            .count()
            .await? as i64;
        let last_update = laravel::now().timestamp();
        // The legacy column is NOT NULL even before a domain has any parsed links.
        let last_parsed = Some(last_parsed.unwrap_or(last_update));

        if let Some(mut info) = DomainInfo::query()
            .filter(DomainInfo::domain_id.eq(domain.id))
            .first()
            .await?
        {
            info.update()
                .domain(domain.domain)
                .last_update(last_update)
                .last_parsed(last_parsed)
                .free(free)
                .await?;
        } else {
            create!(DomainInfo {
                domain: domain.domain,
                domain_id: domain.id,
                last_update,
                last_parsed,
                free,
            })
            .await?;
        }
    }

    Ok(())
}
