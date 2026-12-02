use laravel::config::Section;
use laravel::console::{Console, command};
use laravel::http::client;

use crate::config::services::Ahrefs;
use crate::models::DomainAutomationLead;

/// Fetch Ahrefs domain ratings for automation leads.
#[command("ahrefs:get-domains-rating")]
async fn get_domains_rating(console: &mut Console, ahrefs: Section<Ahrefs>) -> laravel::Result<()> {
    let domains = DomainAutomationLead::query()
        .filter(DomainAutomationLead::domain_raiting.is_null())
        .get()
        .await?;
    console.info(format!("Total domains to process: {}", domains.len()));

    for mut domain in domains {
        match fetch_rating(&domain.domain, &ahrefs).await {
            Ok(rating) => {
                console.info(format!("Fetched Ahrefs rating for {}: {rating}", domain.domain));
                domain.update().domain_raiting(Some(rating)).await?;
            }
            Err(error) => {
                tracing::error!(domain = %domain.domain, %error, "Ahrefs rating failed");
                console.error(format!("Error fetching Ahrefs rating for {}: {error}", domain.domain));
            }
        }
    }
    Ok(())
}

async fn fetch_rating(domain: &str, ahrefs: &Ahrefs) -> laravel::Result<String> {
    let api_key = ahrefs
        .api_key
        .as_deref()
        .filter(|key| !key.is_empty())
        .ok_or_else(|| std::io::Error::other("AHREFS_API_KEY is not configured."))?;
    let date = laravel::now().date().to_string();
    let response: serde_json::Value = client::get(&ahrefs.api_url)
        .token(api_key)
        .accept_json()
        .query([
            ("protocol", "https"),
            ("target", domain),
            ("date", &date),
            ("output", "json"),
        ])
        .ensure_successful()
        .await?
        .json()?;
    let rating = &response["domain_rating"]["domain_rating"];
    if rating.is_null() {
        return Err(std::io::Error::other("Invalid Ahrefs response: domain rating missing.").into());
    }
    Ok(rating.as_str().map(str::to_owned).unwrap_or_else(|| rating.to_string()))
}
