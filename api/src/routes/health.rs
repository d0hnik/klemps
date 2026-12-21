use actix_web::{
    Scope, get,
    web::{Data, scope},
};

use crate::{dto::health::HealthResponse, resources::Resources};

#[get("/health")]
async fn check(resources: Data<Resources>) -> HealthResponse {
    resources.services.health.check()
}

pub fn health_routes() -> Scope {
    scope("").service(check)
}
