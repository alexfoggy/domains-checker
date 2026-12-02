use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);
    if env.get::<String>("DB_CONNECTION").is_none() {
        database.default = "mysql".into();
    }

    database
        .add_connection(
            "mysql",
            ConnectionConfig::new("mysql://domains_checker@127.0.0.1/domains_checker"),
        )
        .add_connection(
            "sqlite",
            ConnectionConfig::new("sqlite://database/database.sqlite?mode=rw"),
        )
        .apply_env(env);

    database
}
