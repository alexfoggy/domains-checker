use std::time::Duration;

use laravel::config::Section;
use laravel::console::{Console, command};
use laravel::http::client;

use crate::config::services::RapidApi;
use crate::models::AvailableDomain;

const RATE_LIMIT: &str =
    "{\"message\":\"You have exceeded the rate limit per minute for your plan, PRO, by the API provider\"}";

/// Check pending available domains with RapidAPI NS lookup.
#[command("domains:check")]
async fn check_pending(console: &mut Console, rapid: Section<RapidApi>) -> laravel::Result<()> {
    check(console, &rapid, Some(0), true).await
}

/// Recheck confirmed available domains with RapidAPI NS lookup.
#[command("domainsaval:check")]
async fn check_confirmed(console: &mut Console, rapid: Section<RapidApi>) -> laravel::Result<()> {
    check(console, &rapid, Some(1), true).await
}

/// Recheck every available domain with RapidAPI NS lookup.
#[command("domains:checkagain")]
async fn check_again(console: &mut Console, rapid: Section<RapidApi>) -> laravel::Result<()> {
    check(console, &rapid, None, false).await
}

async fn check(
    console: &mut Console,
    rapid: &RapidApi,
    status: Option<i64>,
    skip_extensions: bool,
) -> laravel::Result<()> {
    let mut query = AvailableDomain::query();
    if let Some(status) = status {
        query = query.filter(AvailableDomain::status.eq(status));
    }
    let domains = query.get().await?;
    for mut domain in domains {
        let target = if skip_extensions {
            super::namecheap_check::normalize_domain(&domain.domain)
        } else {
            domain.domain.replace("https://", "")
        };
        if skip_extensions && !has_right_end(&target) {
            domain.update().status(2).await?;
            continue;
        }
        let body = lookup(rapid, &target).await?;
        if body == "{}" {
            domain.update().status(1).await?;
            console.info(format!("true {target}"));
        } else if body != RATE_LIMIT {
            domain.update().status(2).await?;
            console.info(format!("false {target}"));
        }
        tokio::time::sleep(Duration::from_secs(6)).await;
    }
    Ok(())
}

async fn lookup(rapid: &RapidApi, domain: &str) -> laravel::Result<String> {
    let api_key = rapid
        .api_key
        .as_deref()
        .filter(|key| !key.is_empty())
        .ok_or_else(|| std::io::Error::other("RAPIDAPI_KEY is not configured"))?;
    let response = client::get(&rapid.api_url)
        .query([("domain", domain)])
        .header("X-RapidAPI-Host", "zozor54-whois-lookup-v1.p.rapidapi.com")
        .header("X-RapidAPI-Key", api_key)
        .await?;
    Ok(response.text().into_owned())
}

fn has_right_end(domain: &str) -> bool {
    !["shtml", "html", "htm", "phtml", "txt", "asp", "aspx"].contains(&domain.rsplit('.').next().unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::has_right_end;

    #[test]
    fn excludes_document_extensions() {
        assert!(!has_right_end("example.com/file.html"));
        assert!(has_right_end("example.com"));
    }
}
