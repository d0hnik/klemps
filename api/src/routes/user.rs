use actix_web::{
    Scope, get, patch,
    web::{Data, Json, scope},
};

use crate::{
    auth::AuthenticatedUser,
    dto::user::{UpdateProfileRequest, UserDTO},
    error::ApiError,
    resources::Resources,
};

#[get("/me")]
async fn get_me(resources: Data<Resources>, user: AuthenticatedUser) -> Result<UserDTO, ApiError> {
    resources
        .services
        .user_service
        .get_current_user(user.id())
        .await
}

#[patch("/me")]
async fn update_profile(
    resources: Data<Resources>,
    user: AuthenticatedUser,
    request: Json<UpdateProfileRequest>,
) -> Result<UserDTO, ApiError> {
    resources
        .services
        .user_service
        .update_profile(user.id(), request.into_inner())
        .await
}

pub fn user_routes() -> Scope {
    scope("/users").service(get_me).service(update_profile)
}
