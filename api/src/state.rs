use std::sync::Arc;

use sqlx::PgPool;

use crate::{
    config::Config,
    services::{health_service::HealthService, user_service::UserService},
};

pub struct Resources {
    config: Config,
    pool: PgPool,
    services: Services,
}

pub struct Services {
    pub health_service: Arc<HealthService>,
    pub user_service: Arc<UserService>,
}

impl Resources {
    pub fn new(config: Config, pool: PgPool) -> Arc<Self> {
        // Constructors may store the weak link, but it only upgrades after startup.
        Arc::new_cyclic(|resources| Self {
            config,
            pool,
            services: Services {
                health_service: Arc::new(HealthService::new()),
                user_service: Arc::new(UserService::new(resources.clone())),
            },
        })
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    pub fn services(&self) -> &Services {
        &self.services
    }
}
