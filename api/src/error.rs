use actix_web::{HttpResponse, ResponseError, http::StatusCode};
use serde::Serialize;
use thiserror::Error;

use crate::domain::user::{InvalidAvatarId, UsernameError};

#[derive(Serialize)]
struct ErrorResponse {
    code: &'static str,
    message: String,
}

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("{0} not found")]
    NotFound(String),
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
        }
    }
}

impl ResponseError for ApiError {
    fn status_code(&self) -> StatusCode {
        match self {
            ApiError::NotFound(_) => StatusCode::NOT_FOUND,
            ApiError::UsernameTaken => StatusCode::CONFLICT,
            ApiError::InvalidUsername(_) | ApiError::InvalidAvatar(_) => StatusCode::BAD_REQUEST,
            ApiError::PayloadTooLarge => StatusCode::BAD_REQUEST,
            ApiError::InvalidRequest => StatusCode::BAD_REQUEST,
            ApiError::RateLimited => StatusCode::TOO_MANY_REQUESTS,
        }
    }

    fn error_response(&self) -> HttpResponse {
        HttpResponse::build(self.status_code()).json(ErrorResponse {
            code: self.code(),
            message: self.to_string(),
        })
    }
}
