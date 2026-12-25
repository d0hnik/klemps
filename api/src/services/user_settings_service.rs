use sqlx::PgPool;

use crate::{
    db::{self, error::DbError},
    domain::{ids::UserId, user_settings::UserLanguage},
    dto::user_settings::{UpdateUserSettingsRequest, UserSettingsDTO},
    error::ApiError,
};

pub struct UserSettingsService {
    pub pool: PgPool,
}

impl UserSettingsService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_user_settings(&self, user_id: UserId) -> Result<UserSettingsDTO, ApiError> {
        db::user_settings::find_by_id(&self.pool, user_id)
            .await?
            .map(UserSettingsDTO::from)
            .ok_or(ApiError::NotFound("UserSettings"))
    }

    pub async fn update_user_settings(
        &self,
        user_id: UserId,
        request: UpdateUserSettingsRequest,
    ) -> Result<UserSettingsDTO, ApiError> {
        let user_language = request.user_language.map(UserLanguage::new).transpose()?;

        let response = db::user_settings::update_user_settings(
            &self.pool,
            user_id,
            request.sound_enabled,
            request.music_enabled,
            user_language,
        )
        .await
        .map_err(|e| match e {
            DbError::NotFound => ApiError::NotFound("UserSettings"),
            other => other.into(),
        })?;

        Ok(UserSettingsDTO::from(response))
    }
}
