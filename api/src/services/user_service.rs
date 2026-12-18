use std::sync::{Arc, Weak};

use crate::{
    db::{error::DbError, user},
    domain::{ids::UserId, user::User},
    state::Resources,
};

pub struct UserService {
    resources: Weak<Resources>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum UserServiceError {
    ResourcesUnavailable,
    UserNotFound,
    Database(DbError),
}

impl UserService {
    pub(crate) fn new(resources: Weak<Resources>) -> Self {
        Self { resources }
    }

    fn resources(&self) -> Result<Arc<Resources>, UserServiceError> {
        self.resources
            .upgrade()
            .ok_or(UserServiceError::ResourcesUnavailable)
    }

    pub async fn get_user(&self, id: UserId) -> Result<User, UserServiceError> {
        user::find_by_id(self.resources()?.pool(), id)
            .await
            .map_err(UserServiceError::Database)?
            .ok_or(UserServiceError::UserNotFound)
    }
}
