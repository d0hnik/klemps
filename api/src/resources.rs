use sqlx::PgPool;

use crate::{
    auth::{AuthError, JwtVerifier},
    config::Config,
    services::Services,
};

pub struct Resources {
    pub services: Services,
    pub pool: PgPool,
    pub config: Config,
    pub auth: JwtVerifier,
}

impl Resources {
    pub fn new(pool: PgPool, config: Config) -> Result<Self, AuthError> {
        let auth_config = JwtVerifier::new(&config.auth_config)?;
        Ok(Self {
            services: Services::new(pool.clone()),
            pool,
            config,
            auth: auth_config,
        })
    }
}
