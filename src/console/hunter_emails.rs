use laravel::config::Section;
use laravel::console::{Console, command};
use laravel::db;
use laravel::http::client;

use crate::config::services::Hunter;
use crate::models::DomainAutomationLead;

/// Fetch up to three Hunter email addresses for each low rating domain.
#[command("hunter:get-emails-from-domains")]
async fn get_emails(console: &mut Console, hunter: Section<Hunter>) -> laravel::Result<()> {
    let domains = DomainAutomationLead::query()
        .filter(
            DomainAutomationLead::is_hunter_synced.eq(false)
                & DomainAutomationLead::domain_raiting.is_not_null()
                & DomainAutomationLead::domain_raiting.le("40"),
        )
        .get()
        .await?;
    console.info(format!("Total domains to process: {}", domains.len()));

    for domain in domains {
        let result = fetch_and_store(&domain, &hunter).await;
        match result {
            Ok(()) => console.info(format!("Fetched Emails for {}", domain.domain)),
            Err(error) => {
                tracing::error!(domain = %domain.domain, %error, "Hunter email search failed");
                console.error(format!("Error fetching Emails for {}: {error}", domain.domain));
            }
        }
    }
    Ok(())
}

async fn fetch_and_store(domain: &DomainAutomationLead, hunter: &Hunter) -> laravel::Result<()> {
    let api_key = hunter
        .api_key
        .as_deref()
        .filter(|key| !key.is_empty())
        .ok_or_else(|| std::io::Error::other("HUNTER_API_KEY is not configured."))?;
    let response = client::get(format!("{}/v2/domain-search", hunter.base_url.trim_end_matches('/')))
        .accept_json()
        .query([("domain", domain.domain.as_str()), ("api_key", api_key)])
        .await?;
    let emails: Vec<String> = if response.status() == 404 {
        Vec::new()
    } else {
        let payload: serde_json::Value = response.ensure_successful()?.json()?;
        payload["data"]["emails"]
            .as_array()
            .ok_or_else(|| std::io::Error::other("Hunter response has no emails array"))?
            .iter()
            .filter_map(|email| email["value"].as_str().map(str::to_owned))
            .take(3)
            .collect()
    };

    let lead_id = domain.id;
    db::transaction(async |tx| {
        for email in emails {
            let now = laravel::now().timestamp();
            db::query!(tx, "INSERT INTO domains_automation_lead_emails (domain_automation_lead_id, email, is_hunder_lead_created, created_at, updated_at) VALUES ({lead_id}, {email}, 0, {now}, {now})")
                .insert()
                .await?;
        }
        let now = laravel::now().timestamp();
        db::query!(tx, "UPDATE domains_automation_leads SET is_hunter_synced = 1, updated_at = {now} WHERE id = {lead_id}")
            .update()
            .await?;
        Ok(())
    }).await
}
