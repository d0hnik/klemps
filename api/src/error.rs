use crate::domain::user::{InvalidAvatarId, UsernameError};

#[derive(Debug, Error, Debug, Error)]
pub enum ApiError {
    #[error("{0} not found")]
    NotFound(String),
    #[error("Username already taken")]
    UsernameTaken,
    #[error("Username error: {0}")]
    InvalidUsername(UsernameError),
    #[error("Invalid avatar: {0}")]
    InvalidAvatar(InvalidAvatarId),
}
