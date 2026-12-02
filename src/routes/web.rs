use laravel::auth::Authenticate;
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{
    auth, automation_leads, available_domains, domains, domains_to_check, ignored_domains, welcome,
};

pub fn routes(route: &mut Router) {
    route.get("/login", auth::show_login);
    route.post("/login", auth::login);
    route.post("/logout", auth::logout);
    route.get("/password/confirm", auth::show_confirm_password);
    route.post("/password/confirm", auth::confirm_password);
    route.get("/check", available_domains::check);

    route.middleware(Authenticate).group(|route| {
        route.get("/email/verify", auth::verification_notice);
        route.post("/email/resend", auth::resend_verification);
        route.get("/email/verify/{id}/{hash}", auth::verify_email);
        route.get("/", welcome::show);
        route.get("/home", welcome::show);
        route.get("/domains/create", domains::create);
        route.post("/domains/insert", domains::store);
        route.get("/domains/{id}/delete", domains::destroy);
        route.post("/domain/delete/{id}", domains::delete_with_info);
        route.get("/priotiry/{id}", domains::priority);
        route.get("/domainstoignore", ignored_domains::index);
        route.post("/domainstoignore/crete", ignored_domains::store);
        route.get("/domainstoignore/delete/{id}", ignored_domains::destroy);
        route.get("/details/{domain_id}", available_domains::details);
        route.get("/details/status/{id}/{status}", available_domains::update_status);
        route.get("/free/{domain_id}", available_domains::free_from_domain);
        route.get("/list/free", available_domains::free);
        route.get("/domains-automation-leads", automation_leads::index);
        route.post("/domains-automation-leads", automation_leads::store);
        route.get("/domainstocheck/export", domains_to_check::export);
        route.get("/domainsavalible/export", domains_to_check::export_available);
        route.get("/domainstocheck-restart", domains_to_check::restart);
        route.get("/domainstocheck", domains_to_check::index);
        route.get("/domainsavalible", domains_to_check::available);
        route.post("/domainstocheck/create", domains_to_check::upload);
        route.post("/domainstocheck/delete", domains_to_check::delete_selected);
        route.post("/domain/checked", domains_to_check::mark_checked);
        route.post("/domain/{id}/update-tag", domains_to_check::update_tag);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
