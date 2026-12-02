use laravel::config::Section;
use laravel::prelude::*;
use laravel::view::View;
use std::time::Duration;

use crate::config::services::Namecheap;
use crate::console::namecheap_check::{normalize_domain, parse_check, request};
use crate::models::{AvailableDomain, Domain};

pub async fn details(Params(domain_id): Params<i64>) -> laravel::Result<View> {
    let domain = Domain::find_or_fail(domain_id).await?;
    let available = AvailableDomain::query()
        .filter(AvailableDomain::domain_id.eq(domain_id))
        .order_by(AvailableDomain::created_at.desc())
        .paginate(30)
        .await?;
    Ok(view("available_domains", data! { domain, available }))
}

pub async fn free_from_domain(Params(domain_id): Params<i64>) -> laravel::Result<View> {
    let domain = Domain::find_or_fail(domain_id).await?;
    let available = AvailableDomain::query()
        .filter(AvailableDomain::domain_id.eq(domain_id) & AvailableDomain::status.eq(1))
        .order_by(AvailableDomain::created_at.desc())
        .paginate(30)
        .await?;
    Ok(view("available_domains", data! { domain, available }))
}

pub async fn free() -> laravel::Result<View> {
    let available = AvailableDomain::query()
        .filter(AvailableDomain::status.eq(1))
        .order_by(AvailableDomain::created_at.desc())
        .paginate(40)
        .await?;
    Ok(view("available_domains", data! { domain => (), available }))
}

pub async fn update_status(Params((id, status)): Params<(i64, i64)>) -> laravel::Result<Redirect> {
    AvailableDomain::find_or_fail(id).await?.update().status(status).await?;
    Ok(Redirect::back())
}

pub async fn check(namecheap: Section<Namecheap>) -> laravel::Result<String> {
    let domains = AvailableDomain::query().get().await?;
    let mut output = String::new();
    for mut domain in domains {
        let target = normalize_domain(&domain.domain);
        let xml = request(&namecheap, &target).await?;
        match parse_check(&xml, &target)? {
            Some((true, premium)) => {
                if premium {
                    domain.update().status(1).is_premium(1).await?;
                } else {
                    domain.update().status(1).await?;
                }
                output.push_str(&format!("good domain: {target}\n"));
                tokio::time::sleep(Duration::from_secs(6)).await;
            }
            Some((false, _)) => {
                domain.update().status(2).await?;
                output.push_str(&format!("bad one: {target}\n"));
                tokio::time::sleep(Duration::from_secs(6)).await;
            }
            None => {
                domain.update().status(2).await?;
                tokio::time::sleep(Duration::from_secs(3)).await;
            }
        }
    }
    Ok(output)
}
