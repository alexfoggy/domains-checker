use laravel::db::{self, AnyTransaction, Driver};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    if !tx.schema().has_table("users").await? {
        tx.schema().create("users", |table| {
            table.id();
            table.string("name");
            table.string("email").unique();
            table.timestamp("email_verified_at").nullable();
            table.string("password");
            table.remember_token();
            table.string("api_token").nullable().unique();
            table.timestamps();
        }).await?;
    }
    if !tx.schema().has_column("users", "api_token").await? {
        tx.schema().alter("users", |table| {
            table.string("api_token").nullable().unique();
        }).await?;
    }
    // Some legacy rows store Unix milliseconds in this datetime column.
    if db::default_connection()?.driver() == Driver::Sqlite {
        db::query!(tx, "UPDATE users SET email_verified_at = datetime(email_verified_at / 1000, 'unixepoch') WHERE typeof(email_verified_at) = 'integer' AND email_verified_at > 10000000000")
            .update().await?;
    }
    if !tx.schema().has_table("sessions").await? {
        tx.schema().create("sessions", |table| {
            table.string("id").primary();
            table.big_integer("user_id").nullable().index();
            table.string("ip_address").length(45).nullable();
            table.text("user_agent").nullable();
            table.long_text("payload");
            table.timestamp("last_activity").index();
        }).await?;
    }
    if !tx.schema().has_table("domains").await? {
        tx.schema().create("domains", |table| {
            table.id();
            table.string("domain");
            table.tiny_integer("active");
            table.string("same_site").nullable();
            table.timestamps();
        }).await?;
    }
    if !tx.schema().has_column("domains", "same_site").await? {
        tx.schema().alter("domains", |table| {
            table.string("same_site").nullable();
        }).await?;
    }
    if !tx.schema().has_table("domains_info").await? {
        tx.schema().create("domains_info", |table| {
            table.id();
            table.string("domain");
            table.integer("domain_id");
            table.timestamp("last_update");
            table.timestamp("last_parsed");
            table.integer("free");
            table.timestamps();
        }).await?;
    }
    if !tx.schema().has_table("domains_to_check").await? {
        tx.schema().create("domains_to_check", |table| {
            table.id();
            table.string("domain").unique();
            table.tiny_integer("status");
            table.integer("is_checked").default(0);
            table.string("tag").nullable();
            table.timestamps();
        }).await?;
    } else {
        if !tx.schema().has_column("domains_to_check", "is_checked").await? {
            tx.schema().alter("domains_to_check", |table| {
                table.integer("is_checked").default(0);
            }).await?;
        }
        if !tx.schema().has_column("domains_to_check", "tag").await? {
            tx.schema().alter("domains_to_check", |table| {
                table.string("tag").nullable();
            }).await?;
        }
    }
    if !tx.schema().has_table("domains_to_ignore").await? {
        tx.schema().create("domains_to_ignore", |table| {
            table.id();
            table.string("domain").unique();
            table.timestamps();
        }).await?;
    }
    if !tx.schema().has_table("parsed_links").await? {
        tx.schema().create("parsed_links", |table| {
            table.id();
            table.foreign_id("domain_id").references("domains").cascade_on_delete();
            table.text("link");
            table.tiny_integer("parsed");
            table.timestamps();
        }).await?;
    }
    if !tx.schema().has_table("avalaible_domains").await? {
        tx.schema().create("avalaible_domains", |table| {
            table.id();
            table.foreign_id("domain_id").references("domains").cascade_on_delete();
            table.text("domain");
            table.text("from");
            table.tiny_integer("status").default(0);
            table.integer("is_premium").default(0);
            table.timestamps();
        }).await?;
    } else if !tx.schema().has_column("avalaible_domains", "is_premium").await? {
        tx.schema().alter("avalaible_domains", |table| {
            table.integer("is_premium").default(0);
        }).await?;
    }
    if !tx.schema().has_table("domains_automation_leads").await? {
        tx.schema().create("domains_automation_leads", |table| {
            table.id();
            table.string("domain").unique();
            table.string("domain_raiting").nullable();
            table.boolean("is_hunter_synced").default(false);
            table.timestamps();
        }).await?;
    }
    if tx.schema().has_column("domains_automation_leads", "domain_rationg").await?
        && !tx.schema().has_column("domains_automation_leads", "domain_raiting").await? {
        tx.schema().alter("domains_automation_leads", |table| {
            table.rename_column("domain_rationg", "domain_raiting");
        }).await?;
    }
    if !tx.schema().has_table("domains_automation_lead_emails").await? {
        tx.schema().create("domains_automation_lead_emails", |table| {
            table.id();
            table.foreign_id("domain_automation_lead_id").references("domains_automation_leads").cascade_on_delete();
            table.string("email").unique();
            table.boolean("is_hunder_lead_created").default(false);
            table.timestamps();
        }).await?;
    }
    Ok(())
}
