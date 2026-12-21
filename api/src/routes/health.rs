use actix_web::{
    Scope,
    web::{self, Data, Json},
};

use crate::{dto::health::HealthResponse, resources::Resources};

async fn check(resources: Data<Resources>) -> Json<HealthResponse> {
    Json(resources.services.health.check())
}

pub fn health_routes() -> Scope {
    web::scope("").service(web::resource("/health").route(web::get().to(check)))
}
