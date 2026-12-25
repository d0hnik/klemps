use serde::{Deserialize, Serialize};
use typeshare::typeshare;

use crate::domain::{ids::UserId, user::User};

#[typeshare]
#[derive(Debug, Serialize)]
pub struct UserDTO {
    pub user_id: UserId,
    pub avatar_id: u8,
    pub username: String,
}

impl From<User> for UserDTO {
    fn from(user: User) -> Self {
        Self {
            user_id: user.user_id(),
            avatar_id: user.avatar_id().value(),
            username: user.username().as_str().to_string(),
        }
    }
}

#[typeshare]
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateProfileRequest {
    pub username: Option<String>,
    pub avatar_id: Option<u8>,
}
