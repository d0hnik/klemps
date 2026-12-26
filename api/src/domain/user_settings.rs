use thiserror::Error;

use crate::domain::{constants::VALID_USER_LANGUAGES, ids::UserId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserSettings {
    user_id: UserId,
    sound_enabled: bool,
    music_enabled: bool,
    user_language: UserLanguage,
}

impl UserSettings {
    pub fn new(
        user_id: UserId,
        sound_enabled: bool,
        music_enabled: bool,
        user_language: UserLanguage,
    ) -> Self {
        Self {
            user_id,
            sound_enabled,
            music_enabled,
            user_language,
        }
    }

    pub fn user_id(&self) -> UserId {
        self.user_id
    }

    pub fn sound_enabled(&self) -> bool {
        self.sound_enabled
    }

    pub fn music_enabled(&self) -> bool {
        self.music_enabled
    }

    pub fn user_language(&self) -> &str {
        self.user_language.as_str()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UserLanguage(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum UserLanguageError {
    #[error("Invalid user language")]
    InvalidLanguage,
}

impl UserLanguage {
    pub fn new(value: String) -> Result<Self, UserLanguageError> {
        if !VALID_USER_LANGUAGES.contains(&value.as_str()) {
            return Err(UserLanguageError::InvalidLanguage);
        }

        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_user_languages() {
        for value in ["en", "et", "ru"] {
            let user_language = UserLanguage::new(value.to_owned()).unwrap();
            assert_eq!(user_language.as_str(), value);
        }
    }

    #[test]
    fn rejects_unknown_user_languages() {
        for value in ["aa", "a1", "a#b"] {
            assert_eq!(
                UserLanguage::new(value.to_owned()),
                Err(UserLanguageError::InvalidLanguage),
                "input {value:?}"
            );
        }
    }
}
