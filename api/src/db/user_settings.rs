use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    db::error::DbError,
    domain::{
        ids::UserId,
        user_settings::{UserLanguage, UserSettings},
    },
};

#[derive(Debug, sqlx::FromRow)]
struct UserSettingsRow {
    user_id: Uuid,
    sound_enabled: bool,
    music_enabled: bool,
    user_language: String,
}

impl TryFrom<UserSettingsRow> for UserSettings {
    type Error = DbError;

    fn try_from(row: UserSettingsRow) -> Result<Self, Self::Error> {
        let user_language =
            UserLanguage::new(row.user_language).map_err(|_| DbError::InvalidStoredData)?;

        Ok(Self::new(
            UserId::from_uuid(row.user_id),
            row.sound_enabled,
            row.music_enabled,
            user_language,
        ))
    }
}

pub async fn find_by_id(pool: &PgPool, user_id: UserId) -> Result<Option<UserSettings>, DbError> {
    let row = sqlx::query_as::<_, UserSettingsRow>(
        r#"
        SELECT user_id, sound_enabled, music_enabled, user_language
        FROM public.user_settings
        WHERE user_id = $1
        "#,
    )
    .bind(user_id.as_uuid())
    .fetch_optional(pool)
    .await?;

    row.map(UserSettings::try_from).transpose()
}

pub async fn update_user_settings(
    pool: &PgPool,
    user_id: UserId,
    sound_enabled: Option<bool>,
    music_enabled: Option<bool>,
    user_language: Option<UserLanguage>,
) -> Result<UserSettings, DbError> {
    let row = sqlx::query_as::<_, UserSettingsRow>(
        r#"
        UPDATE public.user_settings
        SET
            sound_enabled = COALESCE($1, sound_enabled),
            music_enabled = COALESCE($2, music_enabled),
            user_language = COALESCE($3, user_language)
        WHERE user_id = $4
        RETURNING user_id, sound_enabled, music_enabled, user_language
        "#,
    )
    .bind(sound_enabled)
    .bind(music_enabled)
    .bind(user_language.as_ref().map(UserLanguage::as_str))
    .bind(user_id.as_uuid())
    .fetch_one(pool)
    .await?;

    UserSettings::try_from(row)
}
