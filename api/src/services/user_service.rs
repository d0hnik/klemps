use sqlx::PgPool;

use crate::{
    db::{self, error::DbError},
    domain::{
        ids::UserId,
        user::{AvatarId, Username},
    },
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
        db::user::find_by_id(&self.pool, user_id)
            .await?
            .map(UserDTO::from)
            .ok_or(ApiError::NotFound("User"))
    }

    pub async fn update_profile(
        &self,
        user_id: UserId,
        request: UpdateProfileRequest,
    ) -> Result<UserDTO, ApiError> {
        let username = request.username.map(Username::new).transpose()?;
        let avatar_id = request.avatar_id.map(AvatarId::new).transpose()?;

        let response = db::user::update_profile(&self.pool, user_id, username, avatar_id)
            .await
            .map_err(|e| match e {
                DbError::NotFound => ApiError::NotFound("User"),
                DbError::Conflict => ApiError::UsernameTaken,
                other => other.into(),
            })?;

        Ok(UserDTO::from(response))
    }
}
