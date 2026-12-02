use laravel::console::{Console, command};
use laravel::http::client;
use laravel::model::create;
use scraper::{Html, Selector};
use url::Url;

use crate::models::{AvailableDomain, Domain, DomainToIgnore, ParsedLink};

/// Parse the next domain in the queue and collect unavailable linked domains.
#[command("parse:start")]
async fn start(console: &mut Console) -> laravel::Result<()> {
    let Some(mut domain) = Domain::query().order_by(Domain::updated_at).first().await? else {
        return Ok(());
    };
    domain.update().updated_at(Some(laravel::now().timestamp())).await?;
    console.line(format!("string({}) \"{}\"", domain.domain.len(), domain.domain));
    parse_domain(&domain).await
}

async fn parse_domain(domain: &Domain) -> laravel::Result<()> {
    add_link(domain.id, &domain.domain).await?;
    loop {
        let Some(mut link) = ParsedLink::query()
            .filter(ParsedLink::domain_id.eq(domain.id) & ParsedLink::parsed.eq(0))
            .order_by(ParsedLink::created_at)
            .first()
            .await?
        else {
            break;
        };
        let html = client::get(&link.link)
            .await
            .ok()
            .map(|response| response.text().into_owned());
        if let Some(html) = html {
            let hrefs = {
                let selector = Selector::parse("a[href]").map_err(|error| std::io::Error::other(error.to_string()))?;
                let document = Html::parse_document(&html);
                document
                    .select(&selector)
                    .filter_map(|element| element.value().attr("href").map(str::to_owned))
                    .collect::<Vec<_>>()
            };
            for href in hrefs {
                let Some(candidate) = normalize_href(&domain.domain, &href) else {
                    continue;
                };
                if ParsedLink::query()
                    .filter(ParsedLink::domain_id.eq(domain.id) & ParsedLink::link.eq(&candidate))
                    .exists()
                    .await?
                {
                    continue;
                }
                if domain
                    .same_site
                    .as_deref()
                    .is_some_and(|site| !site.is_empty() && candidate.contains(site))
                {
                    add_link(domain.id, &candidate).await?;
                    continue;
                }
                let parsed = Url::parse(&candidate).map_err(|error| std::io::Error::other(error.to_string()))?;
                let Some(host) = parsed.host_str() else {
                    continue;
                };
                let origin = format!("{}://{host}", parsed.scheme());
                if client::get(&origin).await.is_ok() || host.len() >= 255 {
                    continue;
                }
                if DomainToIgnore::query()
                    .filter(DomainToIgnore::domain.eq(host))
                    .exists()
                    .await?
                {
                    continue;
                }
                if !AvailableDomain::query()
                    .filter(AvailableDomain::domain_id.eq(domain.id) & AvailableDomain::domain.eq(&origin))
                    .exists()
                    .await?
                {
                    create!(AvailableDomain {
                        domain_id: domain.id,
                        domain: origin,
                        source: link.link.clone()
                    })
                    .await?;
                }
            }
        }
        link.update().parsed(1).await?;
    }
    Ok(())
}

async fn add_link(domain_id: i64, link: &str) -> laravel::Result<()> {
    if !ParsedLink::query()
        .filter(ParsedLink::domain_id.eq(domain_id) & ParsedLink::link.eq(link))
        .exists()
        .await?
    {
        create!(ParsedLink {
            domain_id,
            link: link.to_owned(),
            parsed: 0
        })
        .await?;
    }
    Ok(())
}

fn normalize_href(base: &str, href: &str) -> Option<String> {
    let href = href.trim_end_matches('/');
    if !href.contains('.') {
        return None;
    }
    let mut link = if href.starts_with('/') || href.starts_with('?') {
        format!("{base}{href}")
    } else {
        href.to_owned()
    };
    link = link.replace("http://", "https://");
    if !link.starts_with("https://") {
        link = format!("https://{link}");
    }
    if !link.is_ascii() {
        return None;
    }
    let parsed = Url::parse(&link).ok()?;
    let host = parsed.host_str()?;
    if parsed.scheme() != "https"
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || !host
            .split('.')
            .all(|label| !label.is_empty() && label.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-'))
    {
        return None;
    }
    Some(link)
}

#[cfg(test)]
mod tests {
    use super::normalize_href;

    #[test]
    fn normalizes_external_links_like_parser() {
        assert_eq!(
            normalize_href("https://source.test", "http://other.test/"),
            Some("https://other.test".into())
        );
        assert_eq!(normalize_href("https://source.test", "mailto:user@other.test"), None);
    }
}
