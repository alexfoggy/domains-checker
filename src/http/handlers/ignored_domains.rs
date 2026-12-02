use laravel::model::create;
use laravel::prelude::*;
use laravel::view::View;

use crate::models::DomainToIgnore;

#[laravel::input]
#[validate(authenticated)]
pub struct NewIgnoredDomain {
    #[validate(required)]
    domain: String,
}

pub async fn index() -> laravel::Result<View> {
    let domains = DomainToIgnore::query()
        .order_by(DomainToIgnore::id.desc())
        .get()
        .await?;
    Ok(view("ignored_domains", data! { domains }))
}

pub async fn store(Valid(form): Valid<NewIgnoredDomain>) -> laravel::Result<Redirect> {
    if !DomainToIgnore::query()
        .filter(DomainToIgnore::domain.eq(&form.domain))
        .exists()
        .await?
    {
        create!(DomainToIgnore { domain: form.domain }).await?;
    }
    Ok(Redirect::to("/domainstoignore"))
}

pub async fn destroy(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    DomainToIgnore::query()
        .filter(DomainToIgnore::id.eq(id))
        .delete()
        .await?;
    Ok(Redirect::back())
}
