use actix_web::{
    Scope, get, patch,
    web::{Data, Json, scope},
};

use crate::{
    auth::AuthenticatedUser,
    dto::user_settings::{UpdateUserSettingsRequest, UserSettingsDTO},
    error::ApiError,
    resources::Resources,
};

#[get("/me")]
async fn get_user_settings(
    resources: Data<Resources>,
    user: AuthenticatedUser,
) -> Result<UserSettingsDTO, ApiError> {
    resources
        .services
        .user_settings_service
        .get_user_settings(user.id())
        .await
}

#[patch("/me")]
async fn update_user_settings(
    resources: Data<Resources>,
    user: AuthenticatedUser,
    request: Json<UpdateUserSettingsRequest>,
) -> Result<UserSettingsDTO, ApiError> {
    resources
        .services
        .user_settings_service
        .update_user_settings(user.id(), request.into_inner())
        .await
}

pub fn user_settings_routes() -> Scope {
    scope("/user_settings")
        .service(get_user_settings)
        .service(update_user_settings)
}
