# Rust replacement status

The Rust project is at the repository root. The PHP version is archived at `/Users/igorejov/Sites/domains-checker-php-backup-2026-12-01`, and the working tree from immediately before the switch is at `/Users/igorejov/Sites/domains-checker-php-working-2026-12-01`. A separate snapshot of the current, already migrated SQLite file is at `/Users/igorejov/Sites/domains-checker-sqlite-before-rust-cutover-2026-12-01.sqlite`.

## Transferred

- Eight domain models and the user model use the legacy tables and field names, including `avalaible_domains`, `domain_raiting`, and `is_hunder_lead_created`.
- The compatibility migration adds missing tables and columns and converts legacy millisecond email verification dates. The current database has this migration recorded. It has 474,552 queue rows and 2 users, passes `PRAGMA integrity_check`, and matches the separate pre-switch SQLite snapshot byte for byte.
- The PHP domain, web, and API paths have Rust handlers, except public registration and password reset routes, which are intentionally disabled. `/api/user` accepts the legacy un-hashed `api_token` using Bearer, `X-API-TOKEN`, or `?api_token=`. The nullable token column was added because the original SQLite file lacked it.
- Domain, ignore list, available domain, check queue, automation lead, and sign-in pages have server-rendered Rust templates. List filtering, exports, bulk selection, tag editing, and pagination are present. The pages use `public/css/dashboard.css`.
- All 15 original command names are registered. Eight distinct scheduled tasks run, including daily cache clear; the redundant hourly registration of `domainsuploaded:check` was removed because the same command already runs every minute. HTTP workers read API keys from `.env`.

## Verification

- `cargo fmt --check`, `cargo test` against a disposable SQLite copy, and the release build passed.
- Migration passed on fresh disposable copies of the original database; running it against the current database reports no pending migrations.
- HTTP checks passed for guest redirects, main pages, list/export, create/delete/ignore/automation lead actions, queue upload/tag/check/delete, and `/api/user` with and without a token. Public registration and password reset URLs return 404.
- `domains:getInfo` and `domains:clear` ran on disposable data. Namecheap, RapidAPI, Ahrefs, and Hunter workers completed against a local mock API and updated a disposable SQLite database as expected.
- After the source switch, the Rust server returned the login page, protected-route redirects, static stylesheet, API version, and API 401 response using the current database.

## Runtime

The source and database are at their final project paths. Herd proxies `http://domains-checker.test` to the Rust server on `127.0.0.1:43123`; launchd keeps that web process running. The local URL redirects guests to the Rust login page and serves the stylesheet. The scheduler remains stopped. There are 412,267 pending check-queue rows, so starting the minute jobs would make many real Namecheap requests. The mock tests do not verify production provider credentials or exact visual parity with the old Blade pages.
