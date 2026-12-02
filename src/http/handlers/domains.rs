use laravel::model::create;
use laravel::prelude::*;
use laravel::view::View;

use crate::models::{Domain, DomainInfo};
use laravel::time::Timestamp;

#[laravel::input]
#[validate(authenticated)]
pub struct NewDomain {
    #[validate(required)]
    domain: String,
    same_site: Option<String>,
}

pub async fn create() -> View {
    view("domains_create", ())
}

pub async fn store(Valid(form): Valid<NewDomain>) -> laravel::Result<Redirect> {
    create!(Domain {
        domain: form.domain,
        active: 1,
        same_site: form.same_site,
    })
    .await?;
    Ok(Redirect::to("/"))
}

pub async fn destroy(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    Domain::find_or_fail(id).await?.delete().await?;
    Ok(Redirect::to("/"))
}

pub async fn delete_with_info(Params(id): Params<i64>) -> laravel::Result<Json<serde_json::Value>> {
    if id <= 0 {
        return Ok(Json(serde_json::json!({"status": false})));
    }
    Domain::query().filter(Domain::id.eq(id)).delete().await?;
    DomainInfo::query()
        .filter(DomainInfo::domain_id.eq(id))
        .delete()
        .await?;
    Ok(Json(serde_json::json!({"status": true})))
}

pub async fn priority(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let timestamp: Timestamp = "2020-11-29T11:57:20Z".parse()?;
    Domain::query()
        .filter(Domain::id.eq(id))
        .update()
        .updated_at(Some(timestamp))
        .await?;
    laravel::cache::flush().await?;
    Ok(Redirect::to("/"))
}
