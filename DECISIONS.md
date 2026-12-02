# Migration decisions

## Preserve PHP and database versions

The complete PHP project is backed up at `/Users/igorejov/Sites/domains-checker-php-backup-2026-12-01`. Its uncommitted files and original SQLite database are included. The pre-switch working tree remains at `/Users/igorejov/Sites/domains-checker-php-working-2026-12-01`. The current, already migrated SQLite database has a separate snapshot at `/Users/igorejov/Sites/domains-checker-sqlite-before-rust-cutover-2026-12-01.sqlite`.

## Keep the existing SQLite data and legacy names

The Rust app is at the original project path and uses `database/database.sqlite`. The models retain legacy spellings such as `avalaible_domains`, `domain_raiting`, and `is_hunder_lead_created`. The compatibility migration is recorded in the current database. It adds the nullable `api_token` column needed for `/api/user` and converts millisecond `email_verified_at` values to SQLite datetime text. The original values are retained in the PHP backup.

## Preserve entry points

The Rust app keeps the PHP paths, HTTP methods, command names, and schedule, except public registration and password reset routes, which are intentionally disabled. Its templates retain the active page actions and use the dashboard stylesheet. The external API workers have been checked against local mock responses and disposable database data.
