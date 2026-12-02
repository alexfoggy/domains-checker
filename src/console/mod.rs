mod ahrefs_rating;
mod domain_verification;
mod domains_clear;
mod domains_info;
mod hunter_emails;
mod hunter_send;
mod inspire;
pub(crate) mod namecheap_check;
mod parsing;
mod rapidapi_check;
mod uploaded_domains;
mod write_test_domains;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule
        .command("domains:getInfo")
        .every_fifteen_minutes()
        .name("updateInfo")
        .append_output_to("storage/logs/caching.log")
        .without_overlapping();
    schedule
        .command("ahrefs:get-domains-rating")
        .every_minute()
        .name("getAhrefsRating")
        .append_output_to("storage/logs/caching.log")
        .without_overlapping();
    schedule
        .command("hunter:get-emails-from-domains")
        .every_minute()
        .name("getEmailsFromDomains")
        .append_output_to("storage/logs/caching.log")
        .without_overlapping();
    schedule
        .command("hunter:send-new-email-to-hunter")
        .every_minute()
        .name("sendNewEmailToHunter")
        .append_output_to("storage/logs/caching.log")
        .without_overlapping();
    schedule
        .command("namecheap:checknew")
        .every_minute()
        .name("checkDomains")
        .append_output_to("storage/logs/caching.log")
        .without_overlapping();
    schedule
        .command("domainsuploaded:check")
        .hourly()
        .name("checkuploaded")
        .append_output_to("storage/logs/caching.log")
        .without_overlapping();
    schedule
        .command("domainsuploaded:check")
        .every_minute()
        .name("checkFromUploaded")
        .append_output_to("storage/logs/caching.log")
        .without_overlapping();
    schedule
        .command("parse:start")
        .daily_at("00:00")
        .name("parsing")
        .append_output_to("storage/logs/caching.log")
        .without_overlapping();
    schedule
        .command("cache:clear")
        .daily()
        .name("cacheClear")
        .append_output_to("storage/logs/caching.log")
        .without_overlapping();
}
