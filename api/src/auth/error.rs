use thiserror::Error;

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("Invalid authentication token")]
    InvalidToken,

    #[error("Signing key not found")]
    UnknownSigningKey,

    #[error("Unable to fetch signing keys")]
    FetchKeys(#[from] reqwest::Error),

    #[error("Invalid signing key")]
    InvalidSigningKey,
}
