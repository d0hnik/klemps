use sqlx::PgPool;

use crate::{config::Config, services::Services};

pub struct Resources {
    pub services: Services,
    pub pool: PgPool,
    pub config: Config,
}

impl Resources {
    pub fn new(pool: PgPool, config: Config) -> Self {
        Self {
            services: Services::new(),
            pool,
            config,
        }
    }
}
