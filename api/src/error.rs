use actix_web::{HttpResponse, ResponseError, http::StatusCode};
use serde::Serialize;
use thiserror::Error;

use crate::{
    auth::AuthError,
    db::error::DbError,
    domain::user::{InvalidAvatarId, UsernameError},
};

#[derive(Serialize)]
struct ErrorResponse {
    code: &'static str,
    message: String,
}

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("{0} not found")]
    NotFound(&'static str),
    #[error("Username already taken")]
    UsernameTaken,
    #[error("Username error: {0}")]
    InvalidUsername(#[from] UsernameError),
    #[error("Invalid avatar: {0}")]
    InvalidAvatar(#[from] InvalidAvatarId),
    #[error("Payload too large")]
    PayloadTooLarge,
    #[error("Invalid Request")]
    InvalidRequest,
    #[error("Rate limited")]
    RateLimited,
    #[error("Conflict")]
    Conflict,
    #[error("Internal server error")]
    InternalServerError,
    #[error("Service temporarily unavailable")]
    ServiceUnavailable,
    #[error("Unauthorized")]
    Unauthorized,
}

impl ApiError {
    fn code(&self) -> &'static str {
        match self {
            ApiError::NotFound(_) => "NOT_FOUND",
            ApiError::UsernameTaken => "USERNAME_TAKEN",
            ApiError::InvalidUsername(_) => "INVALID_USERNAME",
            ApiError::InvalidAvatar(_) => "INVALID_AVATAR",
            ApiError::PayloadTooLarge => "PAYLOAD_TOO_LARGE",
            ApiError::InvalidRequest => "INVALID_REQUEST",
            ApiError::RateLimited => "RATE_LIMITED",
            ApiError::Conflict => "CONFLICT",
            ApiError::InternalServerError => "INTERNAL_SERVER_ERROR",
            ApiError::ServiceUnavailable => "SERVICE_UNAVAILABLE",
            ApiError::Unauthorized => "UNAUTHORIZED",
        }
    }
}

impl ResponseError for ApiError {
    fn status_code(&self) -> StatusCode {
        match self {
            ApiError::NotFound(_) => StatusCode::NOT_FOUND,
            ApiError::UsernameTaken => StatusCode::CONFLICT,
            ApiError::InvalidUsername(_) | ApiError::InvalidAvatar(_) => StatusCode::BAD_REQUEST,
            ApiError::PayloadTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            ApiError::InvalidRequest => StatusCode::BAD_REQUEST,
            ApiError::RateLimited => StatusCode::TOO_MANY_REQUESTS,
            ApiError::Conflict => StatusCode::CONFLICT,
            ApiError::InternalServerError => StatusCode::INTERNAL_SERVER_ERROR,
            ApiError::ServiceUnavailable => StatusCode::SERVICE_UNAVAILABLE,
            ApiError::Unauthorized => StatusCode::UNAUTHORIZED,
        }
    }

    fn error_response(&self) -> HttpResponse {
        HttpResponse::build(self.status_code()).json(ErrorResponse {
            code: self.code(),
            message: self.to_string(),
        })
    }
}

impl From<DbError> for ApiError {
    fn from(value: DbError) -> Self {
        match value {
            DbError::NotFound => ApiError::NotFound("Resource"),
            DbError::Conflict => ApiError::Conflict,
            DbError::InvalidStoredData => ApiError::InternalServerError,
            DbError::DatabaseUnavailable => ApiError::ServiceUnavailable,
            DbError::Unexpected => ApiError::InternalServerError,
        }
    }
}

impl From<AuthError> for ApiError {
    fn from(value: AuthError) -> Self {
        match value {
            AuthError::InvalidToken | AuthError::UnknownSigningKey => ApiError::Unauthorized,
            AuthError::FetchKeys(_) => ApiError::ServiceUnavailable,
            AuthError::InvalidSigningKey => ApiError::InternalServerError,
        }
    }
}
