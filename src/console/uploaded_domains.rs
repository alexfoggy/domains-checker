use std::collections::HashMap;
use std::time::Duration;

use laravel::config::Section;
use laravel::console::{Console, command};

use crate::config::services::Namecheap;
use crate::models::DomainToCheck;

use super::namecheap_check::{normalize_domain, request};

/// Check uploaded pending domains in Namecheap batches of 49.
#[command("domainsuploaded:check")]
async fn check_uploaded(console: &mut Console, namecheap: Section<Namecheap>) -> laravel::Result<()> {
    let mut last_id = 0;
    loop {
        let domains = DomainToCheck::query()
            .filter(DomainToCheck::status.eq(0) & DomainToCheck::id.gt(last_id))
            .order_by(DomainToCheck::id)
            .limit(49)
            .get()
            .await?;
        let Some(last_domain) = domains.last() else {
            break;
        };
        last_id = last_domain.id;
        let mut requested: HashMap<String, Vec<i64>> = HashMap::new();
        let mut names = Vec::new();
        let mut invalid_ids = Vec::new();
        for domain in &domains {
            let name = normalize_domain(&domain.domain).to_ascii_lowercase();
            if name.is_empty() {
                invalid_ids.push(domain.id);
                continue;
            }
            requested
                .entry(name.clone())
                .or_insert_with(|| {
                    names.push(name);
                    Vec::new()
                })
                .push(domain.id);
        }
        if !invalid_ids.is_empty() {
            DomainToCheck::query()
                .filter(DomainToCheck::id.is_in(&invalid_ids) & DomainToCheck::status.eq(0))
                .update()
                .status(2)
                .await?;
        }
        if names.is_empty() {
            continue;
        }

        let list = names.join(",");
        let xml = request(&namecheap, &list).await?;
        let updates = parse_response(&xml, &requested)?;
        for status in [1, 2] {
            let ids = updates
                .iter()
                .filter_map(|(id, value)| (*value == status).then_some(*id))
                .collect::<Vec<_>>();
            if ids.is_empty() {
                continue;
            }
            DomainToCheck::query()
                .filter(DomainToCheck::id.is_in(&ids) & DomainToCheck::status.eq(0))
                .update()
                .status(status)
                .await?;
        }
        console.info(format!("checked {} uploaded domains", updates.len()));
        tokio::time::sleep(Duration::from_secs(5)).await;
    }
    Ok(())
}

fn parse_response(xml: &str, requested: &HashMap<String, Vec<i64>>) -> laravel::Result<HashMap<i64, i64>> {
    let document = roxmltree::Document::parse(xml).map_err(|error| std::io::Error::other(error.to_string()))?;
    let mut updates = HashMap::new();
    for result in document
        .descendants()
        .filter(|node| node.is_element() && node.tag_name().name() == "DomainCheckResult")
    {
        let Some(domain) = result.attribute("Domain") else {
            continue;
        };
        let name = normalize_domain(domain).to_ascii_lowercase();
        let Some(ids) = requested.get(&name) else {
            continue;
        };
        let status =
            if result.attribute("Available") == Some("true") && result.attribute("IsPremiumName") != Some("true") {
                1
            } else {
                2
            };
        for id in ids {
            updates.insert(*id, status);
        }
    }
    let mut provider_error = None;
    for error in document
        .descendants()
        .filter(|node| node.is_element() && node.tag_name().name() == "Error")
    {
        let Some(message) = error.text() else { continue };
        provider_error.get_or_insert(message);
        if let Some(name) = message.split('\'').nth(1) {
            if let Some(ids) = requested.get(&normalize_domain(name).to_ascii_lowercase()) {
                for id in ids {
                    updates.entry(*id).or_insert(2);
                }
            }
        }
    }
    if updates.is_empty() {
        return Err(std::io::Error::other(format!(
            "Namecheap returned no matching domain results: {}",
            provider_error.unwrap_or("empty response")
        ))
        .into());
    }
    Ok(updates)
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::parse_response;

    #[test]
    fn matches_only_batch_domains_and_keeps_unanswered_rows_pending() {
        let requested = HashMap::from([
            ("example.com".to_owned(), vec![1]),
            ("anotherexample.com".to_owned(), vec![2]),
            ("premium.com".to_owned(), vec![3]),
            ("unanswered.com".to_owned(), vec![4]),
        ]);
        let xml = r#"<ApiResponse><CommandResponse>
            <DomainCheckResult Domain="EXAMPLE.COM" Available="true" IsPremiumName="false"/>
            <DomainCheckResult Domain="premium.com" Available="true" IsPremiumName="true"/>
            <DomainCheckResult Domain="outside.com" Available="true" IsPremiumName="false"/>
        </CommandResponse><Errors><Error>Domain 'anotherexample.com' is invalid</Error></Errors></ApiResponse>"#;

        let statuses = parse_response(xml, &requested).unwrap();
        assert_eq!(statuses.get(&1), Some(&1));
        assert_eq!(statuses.get(&2), Some(&2));
        assert_eq!(statuses.get(&3), Some(&2));
        assert_eq!(statuses.get(&4), None);
        assert_eq!(statuses.len(), 3);
    }

    #[test]
    fn rejects_global_provider_errors_without_changing_rows() {
        let requested = HashMap::from([("example.com".to_owned(), vec![1])]);
        let xml =
            r#"<ApiResponse Status="ERROR"><Errors><Error>Invalid API credentials</Error></Errors></ApiResponse>"#;
        assert!(parse_response(xml, &requested).is_err());
    }
}
