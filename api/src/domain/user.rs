use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::domain::ids::UserId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    user_id: UserId,
    username: Username,
    avatar_id: AvatarId,
}

impl User {
    pub fn new(user_id: UserId, username: Username, avatar_id: AvatarId) -> Self {
        Self {
            user_id,
            username,
            avatar_id,
        }
    }

    pub fn user_id(&self) -> UserId {
        self.user_id
    }

    pub fn username(&self) -> &Username {
        &self.username
    }

    pub fn avatar_id(&self) -> AvatarId {
        self.avatar_id
    }

    pub fn change_username(&mut self, username: Username) {
        self.username = username;
    }

    pub fn change_avatar(&mut self, avatar_id: AvatarId) {
        self.avatar_id = avatar_id;
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Username(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum UsernameError {
    #[error("Username is too short")]
    TooShort,
    #[error("Username is too long")]
    TooLong,
    #[error("Username contains invalid characters")]
    InvalidCharacters,
}

impl Username {
    const MIN_LENGTH: usize = 3;
    const MAX_LENGTH: usize = 32;

    pub fn new(value: String) -> Result<Self, UsernameError> {
        if value.len() < Self::MIN_LENGTH {
            return Err(UsernameError::TooShort);
        }

        if value.len() > Self::MAX_LENGTH {
            return Err(UsernameError::TooLong);
        }

        if !value.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return Err(UsernameError::InvalidCharacters);
        }

        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AvatarId(u8);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("Invalid avatar ID: {0}")]
pub struct InvalidAvatarId(pub u8);

impl AvatarId {
    const ALLOWED_IDS: [u8; 4] = [1, 2, 3, 4];

    pub fn new(value: u8) -> Result<Self, InvalidAvatarId> {
        if !Self::ALLOWED_IDS.contains(&value) {
            return Err(InvalidAvatarId(value));
        }

        Ok(Self(value))
    }

    pub fn value(self) -> u8 {
        self.0
    }
}

impl Default for AvatarId {
    fn default() -> Self {
        Self(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn accepts_valid_usernames() {
        for value in ["Alex", "Guest_123", "ABC", "123", "___", "aB_12"] {
            let username = Username::new(value.to_owned()).unwrap();
            assert_eq!(username.as_str(), value);
        }
    }

    #[test]
    fn accepts_minimum_length_username() {
        assert!(Username::new("a".repeat(3)).is_ok());
    }

    #[test]
    fn accepts_maximum_length_username() {
        assert!(Username::new("a".repeat(32)).is_ok());
    }

    #[test]
    fn rejects_too_short_usernames() {
        for value in ["", "a", "ab"] {
            assert_eq!(
                Username::new(value.to_owned()),
                Err(UsernameError::TooShort),
                "input {value:?}"
            );
        }
    }

    #[test]
    fn rejects_too_long_usernames() {
        assert_eq!(Username::new("a".repeat(33)), Err(UsernameError::TooLong));
    }

    fn assert_invalid_characters(value: &str) {
        assert_eq!(
            Username::new(value.to_owned()),
            Err(UsernameError::InvalidCharacters),
            "input {value:?}"
        );
    }

    #[test]
    fn rejects_whitespace() {
        for value in ["Alex ", " Alex", "John Doe", "   ", "Alex\n", "Al\tex"] {
            assert_invalid_characters(value);
        }
    }

    #[test]
    fn rejects_special_characters() {
        for value in ["Alex!", "John-Doe", "Alex.123", "user@name", "a$b"] {
            assert_invalid_characters(value);
        }
    }

    #[test]
    fn rejects_non_ascii_characters() {
        for value in ["Žan", "André", "Алекс", "Alex🎮"] {
            assert_invalid_characters(value);
        }
    }

    #[test]
    fn accepts_available_avatars() {
        for id in [1, 2, 3, 4] {
            assert_eq!(AvatarId::new(id).unwrap().value(), id);
        }
    }

    #[test]
    fn rejects_unavailable_avatars() {
        for id in [0, 5, 255] {
            assert_eq!(AvatarId::new(id), Err(InvalidAvatarId(id)));
        }
    }

    #[test]
    fn default_avatar_is_valid_and_has_id_one() {
        assert_eq!(AvatarId::new(1), Ok(AvatarId::default()));
    }

    #[test]
    fn profile_changes_preserve_identity_and_unrelated_fields() {
        let id = UserId::from_uuid(Uuid::from_u128(42));
        let username = Username::new("Guest_42".to_owned()).unwrap();
        let avatar = AvatarId::new(3).unwrap();
        let mut user = User::new(id, username, avatar);

        assert_eq!(user.username().as_str(), "Guest_42");
        assert_eq!(user.avatar_id(), avatar);

        user.change_username(Username::new("Alex".to_owned()).unwrap());
        assert_eq!(user.user_id(), id);
        assert_eq!(user.username().as_str(), "Alex");
        assert_eq!(user.avatar_id(), avatar);

        user.change_avatar(AvatarId::new(2).unwrap());
        assert_eq!(user.user_id(), id);
        assert_eq!(user.username().as_str(), "Alex");
        assert_eq!(user.avatar_id().value(), 2);
    }
}
