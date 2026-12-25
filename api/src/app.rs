use std::{io, net::TcpListener};

use actix_web::{
    App, HttpResponse, HttpServer, ResponseError,
    dev::Server,
    error::JsonPayloadError,
    web::{Data, JsonConfig, PathConfig, QueryConfig, ServiceConfig, scope, to},
};
use sqlx::PgPool;

use crate::{
    config::{Config, RateLimitSettings},
    error::ApiError,
    middleware::{
        cors::cors,
        logger,
        rate_limit::{SharedStore, new_store, rate_limit},
    },
    resources::Resources,
    routes::{health::health_routes, user::user_routes, user_settings::user_settings_routes},
};

pub const MAX_JSON_BYTES: usize = 64 * 1024;

pub fn create_server(listener: TcpListener, config: Config, pool: PgPool) -> io::Result<Server> {
    let resources = Data::new(Resources::new(pool, config.clone()).map_err(io::Error::other)?);
    let limiter_store = new_store();

    Ok(HttpServer::new(move || {
        App::new()
            .app_data(resources.clone())
            .app_data(json_config())
            .app_data(query_config())
            .app_data(path_config())
            .wrap(cors(&config.cors_allowed_origins))
            .wrap(logger())
            .configure(|cfg| configure_routes(cfg, limiter_store.clone(), &config.rate_limit))
            .default_service(to(not_found))
    })
    .listen(listener)?
    .run())
}

pub fn configure_routes(
    cfg: &mut ServiceConfig,
    limiter_store: SharedStore,
    limits: &RateLimitSettings,
) {
    cfg.service(
        scope("/api")
            .service(
                scope("/v1")
                    .wrap(rate_limit(limits, limiter_store))
                    .service(user_routes())
                    .service(user_settings_routes())
                    .default_service(to(not_found)),
            )
            .service(health_routes()),
    );
}

pub fn json_config() -> JsonConfig {
    JsonConfig::default()
        .limit(MAX_JSON_BYTES)
        .error_handler(|err, _| {
            match err {
                JsonPayloadError::Overflow { .. }
                | JsonPayloadError::OverflowKnownLength { .. } => ApiError::PayloadTooLarge,
                _ => ApiError::InvalidRequest,
            }
            .into()
        })
}

pub fn path_config() -> PathConfig {
    PathConfig::default().error_handler(|_, _| ApiError::InvalidRequest.into())
}

pub async fn not_found() -> HttpResponse {
    ApiError::NotFound("Endpoint").error_response()
}

pub fn query_config() -> QueryConfig {
    QueryConfig::default().error_handler(|_, _| ApiError::InvalidRequest.into())
}
