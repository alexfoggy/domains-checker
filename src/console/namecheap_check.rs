use std::time::Duration;

use laravel::cache;
use laravel::config::Section;
use laravel::console::{Console, command};
use laravel::http::client;

use crate::config::services::Namecheap;
use crate::models::AvailableDomain;

pub(crate) const RATE_LIMIT_KEY: &str = "namecheap:rate-limit-cooldown";
pub(crate) const BATCH_SIZE: usize = 20;
const RATE_LIMIT_COOLDOWN: Duration = Duration::from_secs(60 * 60);

/// Check newly parsed domains with Namecheap.
#[command("namecheap:checknew")]
async fn check_new(console: &mut Console, namecheap: Section<Namecheap>) -> laravel::Result<()> {
    check(console, &namecheap, 0, None).await
}

/// Recheck previously confirmed domains with Namecheap.
#[command("namecheap:recheck")]
async fn recheck(console: &mut Console, namecheap: Section<Namecheap>) -> laravel::Result<()> {
    check(console, &namecheap, 1, None).await
}

/// Recheck up to 1,000 rejected domains with Namecheap.
#[command("namecheap:checkall")]
async fn check_all(console: &mut Console, namecheap: Section<Namecheap>) -> laravel::Result<()> {
    check(console, &namecheap, 2, Some(1000)).await
}

async fn check(console: &mut Console, namecheap: &Namecheap, status: i64, limit: Option<u64>) -> laravel::Result<()> {
    if cache::has(RATE_LIMIT_KEY).await? {
        console.info("Namecheap checks are paused after a rate limit response");
        return Ok(());
    }

    let mut query = AvailableDomain::query()
        .filter(AvailableDomain::status.eq(status))
        .order_by(AvailableDomain::updated_at.desc());
    if let Some(limit) = limit {
        query = query.limit(limit);
    }
    let domains = query.get().await?;
    for (index, batch) in domains.chunks(BATCH_SIZE).enumerate() {
        let targets = batch.iter().map(|domain| normalize_domain(&domain.domain)).collect::<Vec<_>>();
        let response = request(namecheap, &targets.join(",")).await?;
        for (domain, target) in batch.iter().zip(&targets) {
            match parse_check(&response, target)? {
                Some((available, premium)) => {
                    AvailableDomain::find_or_fail(domain.id)
                        .await?
                        .update()
                        .status(if available { 1 } else { 2 })
                        .is_premium(if available && premium { 1 } else { 0 })
                        .await?;
                    console.info(format!("{}: {}", target, if available { "available" } else { "taken" }));
                }
                None => console.info(format!("Namecheap did not return a result for {target}")),
            }
        }
        if (index + 1) * BATCH_SIZE < domains.len() {
            tokio::time::sleep(Duration::from_secs(10)).await;
        }
    }
    Ok(())
}

pub(crate) async fn request(config: &Namecheap, domains: &str) -> laravel::Result<String> {
    if cache::has(RATE_LIMIT_KEY).await? {
        return Err(std::io::Error::other("Namecheap rate limit cooldown is active").into());
    }

    let api_user = required(&config.api_user, "NAMECHEAP_API_USER")?;
    let api_key = required(&config.api_key, "NAMECHEAP_API_KEY")?;
    let username = required(&config.username, "NAMECHEAP_USERNAME")?;
    let client_ip = required(&config.client_ip, "NAMECHEAP_CLIENT_IP")?;
    let response = client::get(&config.api_url)
        .query([
            ("ApiUser", api_user),
            ("ApiKey", api_key),
            ("UserName", username),
            ("Command", "namecheap.domains.check"),
            ("ClientIp", client_ip),
            ("DomainList", domains),
        ])
        .await?;
    if response.status().as_u16() == 429 {
        cache::put(RATE_LIMIT_KEY, true, RATE_LIMIT_COOLDOWN).await?;
        return Err(std::io::Error::other("Namecheap rate limit reached; pausing checks for one hour").into());
    }
    let xml = response.ensure_successful()?.text().into_owned();
    if is_rate_limit_response(&xml) {
        cache::put(RATE_LIMIT_KEY, true, RATE_LIMIT_COOLDOWN).await?;
        return Err(std::io::Error::other("Namecheap rate limit reached; pausing checks for one hour").into());
    }
    Ok(xml)
}

fn is_rate_limit_response(xml: &str) -> bool {
    roxmltree::Document::parse(xml).is_ok_and(|document| {
        document.descendants().any(|node| {
            node.is_element()
                && node.tag_name().name() == "Error"
                && node.text().is_some_and(|text| {
                    let message = text.to_ascii_lowercase();
                    message.contains("too many requests") || message.contains("rate limit")
                })
        })
    })
}

fn required<'a>(value: &'a Option<String>, name: &str) -> laravel::Result<&'a str> {
    value
        .as_deref()
        .filter(|text| !text.is_empty())
        .ok_or_else(|| std::io::Error::other(format!("{name} is not configured")).into())
}

pub(crate) fn normalize_domain(domain: &str) -> String {
    domain
        .replace("https://", "")
        .replace("www.", "")
        .replace('/', "")
        .replace('\r', "")
}

pub(crate) fn parse_check(xml: &str, target: &str) -> laravel::Result<Option<(bool, bool)>> {
    let document = roxmltree::Document::parse(xml).map_err(|error| std::io::Error::other(error.to_string()))?;
    let result = document
        .descendants()
        .find(|node| {
            node.is_element()
                && node.tag_name().name() == "DomainCheckResult"
                && node.attribute("Domain").is_some_and(|name| name.eq_ignore_ascii_case(target))
        });
    if let Some(result) = result {
        return Ok(Some((
            result.attribute("Available") == Some("true"),
            result.attribute("IsPremiumName") == Some("true"),
        )));
    }
    if document.descendants().any(|node| node.is_element() && node.tag_name().name() == "DomainCheckResult") {
        return Ok(None);
    }
    if let Some(error) = document.descendants().find(|node| node.is_element() && node.tag_name().name() == "Error") {
        let message = error.text().unwrap_or("unknown error");
        if !message.contains(target) {
            return Err(std::io::Error::other(format!("Namecheap check failed: {message}")).into());
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::{is_rate_limit_response, normalize_domain, parse_check};

    #[test]
    fn parses_namecheap_availability_and_errors() {
        let xml = r#"<ApiResponse><Errors/><CommandResponse><DomainCheckResult Domain="example.com" Available="true" IsPremiumName="false"/></CommandResponse></ApiResponse>"#;
        assert_eq!(parse_check(xml, "example.com").unwrap(), Some((true, false)));
        let namespaced = r#"<ApiResponse xmlns="http://api.namecheap.com/xml.response"><CommandResponse><DomainCheckResult Domain="example.com" Available="true" IsPremiumName="true"/></CommandResponse></ApiResponse>"#;
        assert_eq!(parse_check(namespaced, "example.com").unwrap(), Some((true, true)));
        assert!(parse_check("<ApiResponse><Errors><Error>bad</Error></Errors></ApiResponse>", "example.com").is_err());
        let batch = r#"<ApiResponse><CommandResponse><DomainCheckResult Domain="other.com" Available="false"/><DomainCheckResult Domain="EXAMPLE.COM" Available="true"/></CommandResponse></ApiResponse>"#;
        assert_eq!(parse_check(batch, "example.com").unwrap(), Some((true, false)));
        assert_eq!(parse_check(batch, "missing.com").unwrap(), None);
        let partial = r#"<ApiResponse><Errors><Error>Domain 'bad.com' is invalid</Error></Errors><CommandResponse><DomainCheckResult Domain="example.com" Available="true"/></CommandResponse></ApiResponse>"#;
        assert_eq!(parse_check(partial, "missing.com").unwrap(), None);
        assert_eq!(normalize_domain("https://www.example.com/"), "example.com");
    }

    #[test]
    fn detects_namecheap_rate_limits() {
        assert!(is_rate_limit_response(
            "<ApiResponse Status=\"ERROR\"><Errors><Error>Too many requests</Error></Errors></ApiResponse>"
        ));
        assert!(!is_rate_limit_response(
            "<ApiResponse Status=\"OK\"><Errors/><CommandResponse/></ApiResponse>"
        ));
    }
}
