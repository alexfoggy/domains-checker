# Domains Checker (Laravel Rust)

This repository now runs the Laravel Rust version of Domains Checker. The complete former PHP project, including its uncommitted work and original SQLite file, is in `/Users/igorejov/Sites/domains-checker-php-backup-2026-12-01`.

The current SQLite database is `database/database.sqlite`. The Rust compatibility migration is already recorded in it; `cargo run -- migrate` reports no pending migrations. `.env` holds local configuration and is ignored by Git. Locally, Herd proxies [domains-checker.test](http://domains-checker.test) to the Rust web process, which launchd keeps running.

For a server build, use Node 22 (at least 22.18). With `nvm` installed:

```sh
nvm install
nvm use
npm ci
npm run build
```

Check `node --version` in the same shell that runs `npm run build`. Older Node releases cannot parse Vite Plus, so an existing system `npm` may fail before the frontend build starts.

```sh
cargo build --release
cargo run -- serve
cargo run -- schedule:work
```

The web process is managed by `~/Library/LaunchAgents/com.igorejov.domains-checker-rust-web.plist`. The scheduler is **not started**: 412,267 domains are pending, and its minute jobs would make real provider requests using `.env` credentials. Start one supervised `schedule:work` process when that workload is intended. See [MAP.md](MAP.md) for coverage and verification.
