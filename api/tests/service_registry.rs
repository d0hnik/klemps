use std::sync::Arc;

use actix_web::{App, test, web::Data};
use klemps_api::{
    config::{Config, RateLimitSettings},
    db::error::DbError,
    domain::ids::UserId,
    routes::health::health_routes,
    services::user_service::UserServiceError,
    state::Resources,
};
use sqlx::{PgPool, postgres::PgConnectOptions};
use uuid::Uuid;

fn resources() -> Arc<Resources> {
    let config = Config {
        host: [127, 0, 0, 1].into(),
        port: 0,
        cors_allowed_origins: vec![],
        rate_limit: RateLimitSettings {
            requests_per_window: 10,
            window_seconds: 60,
        },
        database_url: String::new(),
    };
    Resources::new(config, PgPool::connect_lazy_with(PgConnectOptions::new()))
}

#[actix_web::test]
async fn workers_share_services_and_health_works_without_a_database() {
    let data = Data::from(resources());
    let worker = data.clone();
    assert!(Arc::ptr_eq(
        &data.services().user_service,
        &worker.services().user_service
    ));
    data.pool().close().await;
    let app = test::init_service(App::new().app_data(worker).service(health_routes())).await;
    let request = test::TestRequest::get().uri("/health").to_request();
    let response: serde_json::Value = test::call_and_read_body_json(&app, request).await;
    assert_eq!(response, serde_json::json!({"status": "ok"}));
}

#[actix_web::test]
async fn service_uses_shared_pool_without_keeping_resources_alive() {
    let resources = resources();
    let weak = Arc::downgrade(&resources);
    let users = Arc::clone(&resources.services().user_service);
    let id = UserId::from_uuid(Uuid::new_v4());

    resources.pool().close().await;
    assert_eq!(
        users.get_user(id).await,
        Err(UserServiceError::Database(DbError::DatabaseUnavailable))
    );

    drop(resources);
    assert!(weak.upgrade().is_none());
    assert_eq!(
        users.get_user(id).await,
        Err(UserServiceError::ResourcesUnavailable)
    );
}
