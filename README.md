# Domains Checker (Laravel Rust)

This repository now runs the Laravel Rust version of Domains Checker. The complete former PHP project, including its uncommitted work and original SQLite file, is in `/Users/igorejov/Sites/domains-checker-php-backup-2026-12-01`.

The original data remains in `database/database.sqlite` until the MySQL cutover below. `.env` holds local configuration and is ignored by Git. Locally, Herd proxies [domains-checker.test](http://domains-checker.test) to the Rust web process, which launchd keeps running.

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

## Production MySQL cutover

The application supports MySQL 8 and retains the SQLite driver only to import existing data. On the server, first create an empty `domains_checker` MySQL database and a dedicated user with privileges on that database. Use `utf8mb4`. Keep the password out of the repository and URL-encode any special characters in it when setting `DATABASE_URL`.

Stop the web service and any queue workers or scheduler before copying the SQLite file. The backup lives outside Apache's document root:

```sh
systemctl stop domains-checker
cp -p /var/www/html/database/database.sqlite /root/domains-checker-before-mysql.sqlite
```

Set these values in `/var/www/html/.env`, using the MySQL user's real password:

```ini
DB_CONNECTION=mysql
DATABASE_URL=mysql://domains_checker:PASSWORD@127.0.0.1:3306/domains_checker
```

Then build both binaries, create the MySQL schema, import every existing data table, and restart the web service:

```sh
cd /var/www/html
cargo build --release --bins
./target/release/domains-checker-rust migrate --force
SQLITE_IMPORT_PATH=/root/domains-checker-before-mysql.sqlite ./target/release/import_sqlite_to_mysql
systemctl restart domains-checker
```

The importer refuses nonempty MySQL data tables and wraps the copy in one transaction. It does not change the SQLite file. Compare `users` and `domains_to_check` row counts in both databases before restarting workers. Keep the backup until the site and workers have been verified on MySQL. Because this server previously exposed `.env` through Apache, rotate its existing credentials as part of the cutover.
