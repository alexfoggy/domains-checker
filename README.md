# Domains Checker (Laravel Rust)

This repository now runs the Laravel Rust version of Domains Checker. The complete former PHP project, including its uncommitted work and original SQLite file, is in `/Users/igorejov/Sites/domains-checker-php-backup-2026-12-01`.

The current SQLite database is `database/database.sqlite`. The Rust compatibility migration is already recorded in it; `cargo run -- migrate` reports no pending migrations. `.env` holds local configuration and is ignored by Git. Locally, Herd proxies [domains-checker.test](http://domains-checker.test) to the Rust web process, which launchd keeps running.

For a server build, use Node 22 (at least 22.18). On a server without `nvm`, install it first, then load it into the current Bash shell:

```sh
curl -fsSL https://raw.githubusercontent.com/nvm-sh/nvm/v0.41.0/install.sh | bash
export NVM_DIR="$HOME/.nvm"
. "$NVM_DIR/nvm.sh"
cd /var/www/html
nvm install 22
nvm alias default 22
node --version
npm ci
npm run build
```

Check `node --version` in the same shell that runs `npm run build`. Older Node releases cannot parse Vite Plus, so an existing system `npm` may fail before the frontend build starts.

The Rust build requires Rust 1.99 or newer. On a server with an older system Cargo, install the official Rust toolchain if needed, then select current stable:

```sh
if ! command -v rustup >/dev/null 2>&1; then
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
fi
. "$HOME/.cargo/env"
rustup update stable
rustup default stable
rustc --version
cargo --version
cargo build --release
```

```sh
cargo build --release
cargo run -- serve
cargo run -- schedule:work
```

The web process is managed by `~/Library/LaunchAgents/com.igorejov.domains-checker-rust-web.plist`. The scheduler is **not started**: 412,267 domains are pending, and its minute jobs would make real provider requests using `.env` credentials. Start one supervised `schedule:work` process when that workload is intended. See [MAP.md](MAP.md) for coverage and verification.
