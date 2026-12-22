use actix_web::Resource;

use crate::{domain::health::HealthStatus, dto::health::HealthResponse, error::ApiError};

#[derive(Default)]
pub struct UserService;

impl UserService {
    pub fn new() -> Self {
        Self
    }

    pub async fn get_current_user(
        &self,
        resources: Data<Resources>,
        user_id: UserId,
    ) -> Result<User, ApiError> {
        todo!();
    }

    pub async fn update_profile(
        &self,
        resources: Data<Resources>,
        user_id: UserId,
        request: UpdateProfileRequest,
    ) -> Result<User, ApiError> {
        todo!();
    }
}
