use serde::{Deserialize, Serialize};
use typeshare::typeshare;

use crate::domain::user_settings::UserSettings;

#[typeshare]
#[derive(Debug, Serialize)]
pub struct UserSettingsDTO {
    pub sound_enabled: bool,
    pub music_enabled: bool,
    pub user_language: String,
}

impl From<UserSettings> for UserSettingsDTO {
    fn from(settings: UserSettings) -> Self {
        Self {
            sound_enabled: settings.sound_enabled(),
            music_enabled: settings.music_enabled(),
            user_language: settings.user_language().to_string(),
        }
    }
}

#[typeshare]
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateUserSettingsRequest {
    pub sound_enabled: Option<bool>,
    pub music_enabled: Option<bool>,
    pub user_language: Option<String>,
}
