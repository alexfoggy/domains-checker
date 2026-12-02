use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);
    if env.get::<String>("DB_CONNECTION").is_none() {
        database.default = "sqlite".into();
    }

    database
        .add_connection(
            "sqlite",
            ConnectionConfig::new("sqlite://database/database.sqlite?mode=rw"),
        )
        .apply_env(env);

    database
}
