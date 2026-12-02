use laravel::prelude::*;
use laravel::view::View;

use crate::models::DomainInfo;

#[laravel::auth::page(home)]
pub async fn show() -> laravel::Result<View> {
    let domains = DomainInfo::query().order_by(DomainInfo::id).get().await?;
    Ok(view("domains", data! { domains }))
}
