use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

#[model]
pub struct Domain {
    pub id: i64,
    pub domain: String,
    pub active: i64,
    pub same_site: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[has_many]
    pub parsed_links: HasMany<ParsedLink>,
    #[has_many]
    pub avalaible_domains: HasMany<AvailableDomain>,
}

#[model(table = "domains_info")]
pub struct DomainInfo {
    pub id: i64,
    pub domain: String,
    pub domain_id: i64,
    pub last_update: Timestamp,
    pub last_parsed: Option<Timestamp>,
    pub free: i64,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

#[model(table = "domains_to_check")]
pub struct DomainToCheck {
    pub id: i64,
    pub domain: String,
    pub status: i64,
    #[default]
    pub is_checked: i64,
    pub tag: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

#[model(table = "domains_to_ignore")]
pub struct DomainToIgnore {
    pub id: i64,
    pub domain: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

#[model(table = "avalaible_domains")]
pub struct AvailableDomain {
    pub id: i64,
    pub domain_id: i64,
    pub domain: String,
    #[column("from")]
    pub source: String,
    #[default]
    pub status: i64,
    #[default]
    pub is_premium: i64,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to(foreign_key = "domain_id")]
    pub parent_domain: BelongsTo<Domain>,
}

#[model]
pub struct ParsedLink {
    pub id: i64,
    pub domain_id: i64,
    pub link: String,
    pub parsed: i64,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub domain: BelongsTo<Domain>,
}

#[model(table = "domains_automation_leads")]
pub struct DomainAutomationLead {
    pub id: i64,
    pub domain: String,
    pub domain_raiting: Option<String>,
    #[default]
    pub is_hunter_synced: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[has_many]
    pub emails: HasMany<DomainAutomationLeadEmail>,
}

#[model(table = "domains_automation_lead_emails")]
pub struct DomainAutomationLeadEmail {
    pub id: i64,
    pub domain_automation_lead_id: i64,
    pub email: String,
    #[default]
    pub is_hunder_lead_created: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub domain_automation_lead: BelongsTo<DomainAutomationLead>,
}
