mod health_service;
mod user_service;

use health_service::HealthService;

pub struct Services {
    pub health: HealthService,
}

impl Services {
    pub fn new() -> Self {
        Self {
            health: HealthService::new(),
        }
    }
}
