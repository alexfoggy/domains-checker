mod domains;
mod user;

pub use domains::{
    AvailableDomain, Domain, DomainAutomationLead, DomainAutomationLeadEmail, DomainInfo, DomainToCheck,
    DomainToIgnore, ParsedLink,
};
pub use user::{User, UserFactory};
