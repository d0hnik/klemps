use sqlx::PgPool;

use crate::{
    domain::ids::UserId,
    dto::user::{UpdateProfileRequest, UserDTO},
    error::ApiError,
};

pub struct UserService {
    pub pool: PgPool,
}

impl UserService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_current_user(&self, user_id: UserId) -> Result<UserDTO, ApiError> {
        todo!();
    }

    pub async fn update_profile(
        &self,
        user_id: UserId,
        request: UpdateProfileRequest,
    ) -> Result<UserDTO, ApiError> {
        todo!();
    }
}
