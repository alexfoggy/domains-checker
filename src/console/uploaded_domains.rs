use std::time::Duration;

use laravel::config::Section;
use laravel::console::{Console, command};

use crate::config::services::Namecheap;
use crate::models::DomainToCheck;

use super::namecheap_check::{normalize_domain, request};

/// Check uploaded pending domains in Namecheap batches of 49.
#[command("domainsuploaded:check")]
async fn check_uploaded(console: &mut Console, namecheap: Section<Namecheap>) -> laravel::Result<()> {
    let mut offset = 0;
    loop {
        let domains = DomainToCheck::query()
            .filter(DomainToCheck::status.eq(0))
            .order_by(DomainToCheck::id)
            .offset(offset)
            .limit(49)
            .get()
            .await?;
        if domains.is_empty() {
            break;
        }
        let list = domains
            .iter()
            .map(|domain| normalize_domain(&domain.domain))
            .filter(|domain| !domain.is_empty())
            .collect::<Vec<_>>()
            .join(",");
        let xml = request(&namecheap, &list).await?;
        process_response(console, &xml).await?;
        tokio::time::sleep(Duration::from_secs(5)).await;
        offset += 49;
    }
    Ok(())
}

async fn process_response(console: &mut Console, xml: &str) -> laravel::Result<()> {
    let document = roxmltree::Document::parse(xml).map_err(|error| std::io::Error::other(error.to_string()))?;
    for result in document
        .descendants()
        .filter(|node| node.is_element() && node.tag_name().name() == "DomainCheckResult")
    {
        let Some(domain) = result.attribute("Domain") else {
            continue;
        };
        let status =
            if result.attribute("Available") == Some("true") && result.attribute("IsPremiumName") != Some("true") {
                1
            } else {
                2
            };
        if status == 1 {
            console.info(format!("good domain {domain}"));
        }
        DomainToCheck::query()
            .filter(DomainToCheck::domain.like(format!("%{domain}%")))
            .update()
            .status(status)
            .await?;
    }
    for error in document
        .descendants()
        .filter(|node| node.is_element() && node.tag_name().name() == "Error")
    {
        let Some(name) = error.text().and_then(|text| text.split('\'').nth(1)) else {
            continue;
        };
        DomainToCheck::query()
            .filter(DomainToCheck::domain.like(format!("%{name}%")))
            .update()
            .status(2)
            .await?;
    }
    Ok(())
}
