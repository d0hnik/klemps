use env_logger::{Env, init_from_env};
use klemps_api::{app::create_server, config::Config};
use sqlx::postgres::PgPoolOptions;
use std::{
    io::{self, Error},
    net::TcpListener,
    time::Duration,
};

#[actix_web::main]
async fn main() -> io::Result<()> {
    #[cfg(debug_assertions)]
    dotenvy::from_path(concat!(env!("CARGO_MANIFEST_DIR"), "/.env")).ok();

    init_from_env(Env::default().default_filter_or("info"));

    let config = Config::from_env();

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(5))
        .connect_lazy(&config.database_url)
        .map_err(|_| Error::other("Could not configure the PostgreSQL pool"))?;

    let listener = TcpListener::bind((config.host, config.port))?;

    log::info!("Starting API on {}:{}", config.host, config.port);

    create_server(listener, config, pool)?.await
}
