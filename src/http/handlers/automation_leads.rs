use laravel::model::create;
use laravel::prelude::*;
use laravel::view::View;

use crate::models::DomainAutomationLead;

use super::domains_to_check::clean_domain;

#[laravel::input]
#[validate(authenticated)]
pub struct NewLeads {
    #[validate(required)]
    domains: String,
}

pub async fn index() -> laravel::Result<View> {
    let leads = DomainAutomationLead::query()
        .with(DomainAutomationLead::emails)
        .order_by(DomainAutomationLead::id.desc())
        .paginate(100)
        .await?;
    Ok(view("automation_leads", data! { leads }))
}

pub async fn store(Valid(form): Valid<NewLeads>) -> laravel::Result<Redirect> {
    for line in form.domains.lines() {
        let domain = clean_domain(line)
            .trim_matches(|c: char| c == '.' || c.is_whitespace())
            .to_lowercase();
        if domain.is_empty()
            || DomainAutomationLead::query()
                .filter(DomainAutomationLead::domain.eq(&domain))
                .exists()
                .await?
        {
            continue;
        }
        create!(DomainAutomationLead { domain }).await?;
    }
    Ok(Redirect::to("/domains-automation-leads"))
}
