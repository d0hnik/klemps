mod health_service;
mod user_service;
mod user_settings_service;

use health_service::HealthService;
use sqlx::PgPool;

use crate::services::{user_service::UserService, user_settings_service::UserSettingsService};

pub struct Services {
    pub health: HealthService,
    pub user_service: UserService,
    pub user_settings_service: UserSettingsService,
}

impl Services {
    pub fn new(pool: PgPool) -> Self {
        Self {
            health: HealthService::new(),
            user_service: UserService::new(pool.clone()),
            user_settings_service: UserSettingsService::new(pool),
        }
    }
}
