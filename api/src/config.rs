use std::{env, net::IpAddr, str::FromStr};

use crate::auth::AuthConfig;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RateLimitSettings {
    pub requests_per_window: usize,
    pub window_seconds: u64,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Config {
    pub host: IpAddr,
    pub port: u16,
    pub cors_allowed_origins: Vec<String>,
    pub rate_limit: RateLimitSettings,
    pub database_url: String,
    pub auth_config: AuthConfig,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            host: parse_env("HOST"),
            port: parse_env("PORT"),
            cors_allowed_origins: required_env("CORS_ALLOWED_ORIGINS")
                .split(',')
                .map(str::trim)
                .map(str::to_owned)
                .collect(),
            rate_limit: RateLimitSettings {
                requests_per_window: parse_env("RATE_LIMIT_REQUESTS"),
                window_seconds: parse_env("RATE_LIMIT_WINDOW_SECONDS"),
            },
            database_url: required_env("DATABASE_URL"),
            auth_config: AuthConfig::new(&required_env("SUPABASE_URL")),
        }
    }
}

fn required_env(name: &str) -> String {
    env::var(name).unwrap_or_else(|error| panic!("Could not read {name}: {error}"))
}

fn parse_env<T: FromStr>(name: &str) -> T {
    required_env(name)
        .parse()
        .unwrap_or_else(|_| panic!("Could not parse {name}"))
}
