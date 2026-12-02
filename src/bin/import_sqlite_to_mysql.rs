use std::error::Error;

use laravel::db::sqlx::{
    AssertSqlSafe, Connection, MySql, MySqlConnection, QueryBuilder, Row, SqliteConnection,
    sqlite::SqliteConnectOptions,
};

const TABLES: &[&str] = &[
    "users",
    "password_resets",
    "domains",
    "domains_info",
    "domains_to_check",
    "domains_to_ignore",
    "parsed_links",
    "avalaible_domains",
    "domains_automation_leads",
    "domains_automation_lead_emails",
    "cache",
    "cache_locks",
    "sessions",
    "jobs",
    "job_batches",
    "job_batch_jobs",
    "failed_jobs",
];

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let _ = dotenvy::dotenv();
    let mysql_url = std::env::var("DATABASE_URL")?;
    if !mysql_url.starts_with("mysql://") {
        return Err("DATABASE_URL must use mysql:// before importing".into());
    }

    let sqlite_path = std::env::var("SQLITE_IMPORT_PATH").unwrap_or_else(|_| "database/database.sqlite".to_owned());
    let sqlite_options = SqliteConnectOptions::new().filename(&sqlite_path).read_only(true);
    let mut sqlite = SqliteConnection::connect_with(&sqlite_options).await?;
    let mut mysql = MySqlConnection::connect(&mysql_url).await?;

    for table in TABLES {
        let sql = format!("SELECT COUNT(*) FROM `{table}`");
        let count: i64 = laravel::db::sqlx::query_scalar(AssertSqlSafe(sql.as_str()))
            .fetch_one(&mut mysql)
            .await?;
        if count != 0 {
            return Err(format!("MySQL table {table} is not empty; import requires a fresh database").into());
        }
    }

    let mut tx = mysql.begin().await?;
    for table in TABLES {
        let columns = source_columns(&mut sqlite, table).await?;
        if columns.is_empty() {
            if matches!(*table, "jobs" | "job_batches" | "job_batch_jobs") {
                continue;
            }
            return Err(format!("SQLite table {table} does not exist").into());
        }
        let target_columns = target_columns(table, &columns);
        let select = source_select(table, &columns);
        let mut last_rowid = 0_i64;
        let mut copied = 0_usize;

        loop {
            let sql =
                format!("SELECT rowid AS __rowid, {select} FROM \"{table}\" WHERE rowid > ? ORDER BY rowid LIMIT 250");
            let rows = laravel::db::sqlx::query(AssertSqlSafe(sql.as_str()))
                .bind(last_rowid)
                .fetch_all(&mut sqlite)
                .await?;
            if rows.is_empty() {
                break;
            }

            let mut values = Vec::with_capacity(rows.len());
            for row in &rows {
                last_rowid = row.try_get("__rowid")?;
                let mut record = Vec::with_capacity(columns.len() + 1);
                for column in &columns {
                    record.push(row.try_get::<Option<String>, _>(column.as_str())?);
                }
                if *table == "failed_jobs" && !columns.iter().any(|column| column == "job_id") {
                    let id = record[0].as_deref().ok_or("failed job has no ID")?;
                    let job_id = format!("legacy-{id:0>29}");
                    record.insert(1, Some(job_id));
                }
                values.push(record);
            }

            let mut insert = QueryBuilder::<MySql>::new(format!(
                "INSERT INTO `{table}` ({}) ",
                target_columns
                    .iter()
                    .map(|column| format!("`{}`", column.replace('`', "``")))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
            insert.push_values(&values, |mut row, record| {
                for value in record {
                    row.push_bind(value.as_deref());
                }
            });
            insert.build().execute(&mut *tx).await?;
            copied += values.len();
        }

        println!("{table}: {copied} rows");
    }
    tx.commit().await?;
    println!("Import committed. The SQLite source was not modified.");
    Ok(())
}

async fn source_columns(sqlite: &mut SqliteConnection, table: &str) -> Result<Vec<String>, Box<dyn Error>> {
    let sql = format!("PRAGMA table_info(\"{table}\")");
    let rows = laravel::db::sqlx::query(AssertSqlSafe(sql.as_str()))
        .fetch_all(sqlite)
        .await?;
    rows.iter().map(|row| row.try_get("name").map_err(Into::into)).collect()
}

fn target_columns(table: &str, columns: &[String]) -> Vec<String> {
    let mut target = columns.to_vec();
    if table == "failed_jobs" {
        if !target.iter().any(|column| column == "job_id") {
            target.insert(1, "job_id".to_owned());
        }
        if let Some(exception) = target.iter_mut().find(|column| *column == "exception") {
            *exception = "error".to_owned();
        }
    }
    target
}

fn source_select(table: &str, columns: &[String]) -> String {
    columns
        .iter()
        .map(|column| {
            let expression = if table == "failed_jobs" && column == "exception" {
                "exception"
            } else {
                column.as_str()
            };
            format!(
                "CAST(\"{}\" AS TEXT) AS \"{}\"",
                expression.replace('"', "\"\""),
                column.replace('"', "\"\"")
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}
