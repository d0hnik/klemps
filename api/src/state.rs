use sqlx::PgPool;

use crate::services::{health_service::HealthService, user_service::UserService};

pub struct Services {
    pub health: HealthService,
    pub user_service: UserService,
}

impl Services {
    pub fn new(pool: PgPool) -> Self {
        Self {
            health: HealthService::new(),
            user_service: UserService::new(pool),
        }
    }
}
