use sqlx::PgPool;

use crate::services::health_service::HealthService;

pub struct Services {
    pub health: HealthService,
}

impl Services {
    pub fn new(pool: PgPool) -> Self {
        Self {
            health: HealthService::new(),
        }
    }
}
