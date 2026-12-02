use laravel::config::Section;
use laravel::console::{Console, command};
use laravel::http::client;

use crate::config::services::Hunter;
use crate::models::{DomainAutomationLead, DomainAutomationLeadEmail};

/// Send new lead emails to Hunter and assign their campaigns.
#[command("hunter:send-new-email-to-hunter")]
async fn send_new_emails(console: &mut Console, hunter: Section<Hunter>) -> laravel::Result<u8> {
    let Some(api_key) = hunter.api_key.as_deref().filter(|key| !key.is_empty()) else {
        console.error("Hunter.io API key is missing. Set HUNTER_API_KEY in your environment.");
        return Ok(1);
    };
    let emails = DomainAutomationLeadEmail::query()
        .filter(DomainAutomationLeadEmail::is_hunder_lead_created.eq(false))
        .get()
        .await?;
    if emails.is_empty() {
        console.info("No new emails to send to Hunter.io.");
        return Ok(0);
    }
    console.info(format!("Processing {} emails(s).", emails.len()));

    let (mut ok, mut failed, mut skipped) = (0, 0, 0);
    for mut email in emails {
        let lead = DomainAutomationLead::find_or_fail(email.domain_automation_lead_id).await?;
        let rating = lead.domain_raiting.as_deref();
        let domain_rating = rating
            .and_then(|value| value.parse::<f64>().ok())
            .map(|value| value as i64)
            .ok_or_else(|| std::io::Error::other("domain rating is missing or invalid"))?;
        let mut payload = serde_json::json!({
            "email": email.email,
            "source": "Domain Checker",
            "custom_attributes": {"domainrating": domain_rating, "websiteurl": lead.domain}
        });
        if let Some(list_id) = hunter.leads_list_id {
            payload["leads_list_id"] = serde_json::json!(list_id);
        }
        let base = hunter.base_url.trim_end_matches('/');
        client::put(format!("{base}/v2/leads"))
            .accept_json()
            .query([("api_key", api_key)])
            .json(payload)
            .await?;

        let Some(campaign_id) = campaign_for_rating(rating) else {
            skipped += 1;
            email.update().is_hunder_lead_created(true).await?;
            continue;
        };
        let response = client::post(format!("{base}/v2/campaigns/{campaign_id}/recipients"))
            .accept_json()
            .query([("api_key", api_key)])
            .json(serde_json::json!({"emails": [email.email]}))
            .await?;
        if response.successful() {
            ok += 1;
            email.update().is_hunder_lead_created(true).await?;
        } else {
            failed += 1;
            tracing::warn!(email = %email.email, status = %response.status(), body = %response.text(), "Hunter campaign recipient failed");
            if response.status() == 429 {
                console.error("Hunter.io rate limit reached. Increase --sleep and retry.");
                break;
            }
        }
    }
    console.info(format!("Done. Success: {ok}, Failed: {failed}. Skipped: {skipped}."));
    Ok(if failed > 0 { 1 } else { 0 })
}

fn campaign_for_rating(rating: Option<&str>) -> Option<i64> {
    let Some(rating) = rating else {
        return Some(825245);
    };
    let rating: f64 = rating.parse().ok()?;
    match rating {
        r if r == 0.0 => Some(825255),
        r if r > 0.0 && r < 5.0 => Some(825245),
        r if r >= 5.0 && r < 10.0 => Some(825255),
        r if r >= 10.0 && r < 15.0 => Some(825257),
        r if r >= 15.0 && r < 20.0 => Some(825258),
        r if r >= 20.0 && r < 25.0 => Some(825259),
        r if r >= 25.0 && r < 30.0 => Some(825260),
        r if r >= 30.0 && r < 35.0 => Some(825261),
        r if r >= 35.0 && r < 40.0 => Some(825263),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::campaign_for_rating;

    #[test]
    fn preserves_php_campaign_buckets() {
        assert_eq!(campaign_for_rating(None), Some(825245));
        assert_eq!(campaign_for_rating(Some("0")), Some(825255));
        assert_eq!(campaign_for_rating(Some("7")), Some(825255));
        assert_eq!(campaign_for_rating(Some("39")), Some(825263));
        assert_eq!(campaign_for_rating(Some("40")), None);
    }
}
