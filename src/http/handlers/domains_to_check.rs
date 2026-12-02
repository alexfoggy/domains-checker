use laravel::model::create;
use laravel::prelude::*;
use laravel::view::View;
use std::collections::HashMap;

use crate::models::DomainToCheck;

#[laravel::query]
#[derive(serde::Serialize)]
pub struct Filters {
    tag: Option<String>,
    search: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct Upload {
    #[validate(required)]
    domains: String,
    #[validate(required, max_length(255))]
    tag: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SelectedDomains {
    checkbox: Option<HashMap<String, String>>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct TagUpdate {
    #[validate(max_length(255))]
    tag: Option<String>,
}

pub async fn mark_checked(Valid(form): Valid<SelectedDomains>) -> laravel::Result<Redirect> {
    let ids = selected_ids(form.checkbox);
    if !ids.is_empty() {
        DomainToCheck::query()
            .filter(DomainToCheck::id.is_in(ids))
            .update()
            .is_checked(1)
            .await?;
    }
    Ok(Redirect::back())
}

pub async fn delete_selected(Valid(form): Valid<SelectedDomains>) -> laravel::Result<Redirect> {
    let ids = selected_ids(form.checkbox);
    if !ids.is_empty() {
        DomainToCheck::query()
            .filter(DomainToCheck::id.is_in(ids))
            .delete()
            .await?;
    }
    Ok(Redirect::back())
}

pub async fn update_tag(
    Params(id): Params<i64>,
    Valid(form): Valid<TagUpdate>,
) -> laravel::Result<Json<serde_json::Value>> {
    let tag = form.tag.and_then(|tag| {
        let tag = tag.trim().to_owned();
        (!tag.is_empty()).then_some(tag)
    });
    DomainToCheck::find_or_fail(id).await?.update().tag(tag).await?;
    Ok(Json(
        serde_json::json!({"success": true, "message": "Tag updated successfully"}),
    ))
}

fn selected_ids(checkbox: Option<HashMap<String, String>>) -> Vec<i64> {
    checkbox
        .unwrap_or_default()
        .keys()
        .filter_map(|key| key.parse::<i64>().ok())
        .filter(|id| *id > 0)
        .collect()
}

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<View> {
    list(filters, false).await
}

pub async fn available(Query(filters): Query<Filters>) -> laravel::Result<View> {
    list(filters, true).await
}

async fn list(filters: Filters, available_only: bool) -> laravel::Result<View> {
    let mut query = DomainToCheck::query();
    if available_only {
        query = query.filter(DomainToCheck::status.eq(1) & DomainToCheck::is_checked.ne(1));
    }
    if let Some(ref tag) = filters.tag.as_ref().filter(|value| !value.is_empty()) {
        query = query.filter(DomainToCheck::tag.eq(*tag));
    }
    if let Some(ref search) = filters.search.as_ref().filter(|value| !value.is_empty()) {
        query = query.filter(DomainToCheck::domain.like(format!("%{search}%")));
    }
    let domains = query.order_by(DomainToCheck::id).paginate(100).await?;
    let export_path = if available_only {
        "/domainsavalible/export"
    } else {
        "/domainstocheck/export"
    };
    let encoded = {
        let mut params = url::form_urlencoded::Serializer::new(String::new());
        if let Some(tag) = filters.tag.as_ref().filter(|value| !value.is_empty()) {
            params.append_pair("tag", tag);
        }
        if let Some(search) = filters.search.as_ref().filter(|value| !value.is_empty()) {
            params.append_pair("search", search);
        }
        params.finish()
    };
    let export_url = if encoded.is_empty() {
        export_path.to_owned()
    } else {
        format!("{export_path}?{encoded}")
    };
    let domains_pending = DomainToCheck::query()
        .filter(DomainToCheck::status.eq(0))
        .count()
        .await?;
    let domains_done = DomainToCheck::query()
        .filter(DomainToCheck::status.eq(1))
        .count()
        .await?;
    let domains_taken = DomainToCheck::query()
        .filter(DomainToCheck::status.eq(2))
        .count()
        .await?;
    let mut tags = DomainToCheck::query().distinct().pluck(DomainToCheck::tag).await?;
    tags.retain(|tag: &Option<String>| tag.as_ref().is_some_and(|value| !value.is_empty()));
    tags.sort();
    Ok(view(
        "domains_to_check",
        data! { domains, filters, available_only, export_url, domains_pending, domains_done, domains_taken, tags },
    ))
}

pub async fn upload(Valid(form): Valid<Upload>) -> laravel::Result<Redirect> {
    let tag = form.tag.trim();
    for line in form.domains.split('\n') {
        let domain = clean_domain(line);
        if domain.is_empty()
            || DomainToCheck::query()
                .filter(DomainToCheck::domain.eq(&domain))
                .exists()
                .await?
        {
            continue;
        }
        create!(DomainToCheck {
            domain,
            status: 0,
            tag: Some(tag.to_owned())
        })
        .await?;
    }
    Ok(Redirect::to("/domainstocheck"))
}

pub(crate) fn clean_domain(line: &str) -> String {
    let mut value = line.to_owned();
    for remove in [
        "http://www2.",
        "http://www.",
        "http://",
        "https://www.",
        "https://",
        "https",
        "http",
        "www.",
    ] {
        value = value.replace(remove, "");
    }
    value.split('/').next().unwrap_or_default().trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::clean_domain;

    #[test]
    fn cleans_uploaded_domain_like_php_helper() {
        assert_eq!(clean_domain("https://www.example.com/path\r"), "example.com");
        assert_eq!(clean_domain("  http://www2.example.net  "), "example.net");
    }
}

pub async fn export(Query(filters): Query<Filters>) -> laravel::Result<Response> {
    export_domains(filters, false).await
}

pub async fn export_available(Query(filters): Query<Filters>) -> laravel::Result<Response> {
    export_domains(filters, true).await
}

async fn export_domains(filters: Filters, available_only: bool) -> laravel::Result<Response> {
    let mut query = DomainToCheck::query();
    if available_only {
        query = query.filter(DomainToCheck::status.eq(1) & DomainToCheck::is_checked.ne(1));
    }
    if let Some(tag) = filters.tag.filter(|value| !value.is_empty()) {
        query = query.filter(DomainToCheck::tag.eq(tag));
    }
    if let Some(search) = filters.search.filter(|value| !value.is_empty()) {
        query = query.filter(DomainToCheck::domain.like(format!("%{search}%")));
    }
    let domains = query.order_by(DomainToCheck::id).get().await?;
    let body = domains
        .into_iter()
        .map(|domain| domain.domain)
        .collect::<Vec<_>>()
        .join("\n");
    Ok(body.with_header("content-type", "text/plain; charset=UTF-8"))
}

pub async fn restart() -> laravel::Result<Redirect> {
    DomainToCheck::query()
        .filter(DomainToCheck::status.ne(1) & DomainToCheck::is_checked.ne(1))
        .update()
        .status(0)
        .await?;
    Ok(Redirect::to("/domainstocheck"))
}
