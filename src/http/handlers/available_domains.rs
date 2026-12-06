use laravel::config::Section;
use laravel::prelude::*;
use laravel::view::View;
use std::time::Duration;

use crate::config::services::Namecheap;
use crate::console::namecheap_check::{BATCH_SIZE, normalize_domain, parse_check, request};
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
    for (index, batch) in domains.chunks(BATCH_SIZE).enumerate() {
        let targets = batch.iter().map(|domain| normalize_domain(&domain.domain)).collect::<Vec<_>>();
        let xml = request(&namecheap, &targets.join(",")).await?;
        for (domain, target) in batch.iter().zip(&targets) {
            match parse_check(&xml, target)? {
                Some((available, premium)) => {
                    AvailableDomain::find_or_fail(domain.id)
                        .await?
                        .update()
                        .status(if available { 1 } else { 2 })
                        .is_premium(if available && premium { 1 } else { 0 })
                        .await?;
                    output.push_str(&format!("{} domain: {target}\n", if available { "good" } else { "bad" }));
                }
                None => output.push_str(&format!("no result: {target}\n")),
            }
        }
        if (index + 1) * BATCH_SIZE < domains.len() {
            tokio::time::sleep(Duration::from_secs(10)).await;
        }
    }
    Ok(output)
}
