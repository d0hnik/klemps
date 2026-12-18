use actix_web::{
    Scope,
    web::{self, Data, Json},
};

use crate::{dto::health::HealthResponse, state::Resources};

async fn check(resources: Data<Resources>) -> Json<HealthResponse> {
    Json(resources.services().health_service.check())
}

pub fn health_routes() -> Scope {
    web::scope("").service(web::resource("/health").route(web::get().to(check)))
}
