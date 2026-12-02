# Runtime handoff

The repository root is the Rust app. The previous PHP source and an original database copy are preserved at `/Users/igorejov/Sites/domains-checker-php-backup-2026-12-01`. The current database is `database/database.sqlite`; the Rust migration is already applied. `.env` is ignored by Git.

From this directory:

```sh
cargo build --release
cargo run -- migrate
cargo run -- route:list
cargo run -- schedule:list
cargo run -- serve
```

Herd already proxies `http://domains-checker.test` to the Rust server at `127.0.0.1:43123`. The web process is managed by `~/Library/LaunchAgents/com.igorejov.domains-checker-rust-web.plist` and is running. Run `cargo run -- schedule:work` as a separate supervised process only when the worker schedule should begin using real API credentials; it is currently stopped because 412,267 queue rows are pending. See [MAP.md](MAP.md) for tested behavior and limitations.
