use serde::Deserialize;

use crate::domain::ids::UserId;

#[derive(Debug, Deserialize)]
pub(super) struct Claims {
    pub sub: UserId,
    pub role: String,
}
