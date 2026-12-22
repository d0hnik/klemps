use klemps_api::{
    domain::{
        ids::UserId,
        user::{InvalidAvatarId, UsernameError},
    },
    dto::user::UpdateProfileRequest,
    error::ApiError,
    services::Services,
};
use sqlx::PgPool;
use uuid::Uuid;

use crate::common::create_user;

#[sqlx::test]
#[ignore = "requires tests/run-db.sh"]
async fn get_current_user_returns_existing_profile(pool: PgPool) {
    let services = Services::new(pool);
    let user_id = create_user(&services.user_service.pool).await;

    let fetched_user = services
        .user_service
        .get_current_user(user_id)
        .await
        .unwrap();

    assert_eq!(fetched_user.user_id, user_id);
    assert_eq!(fetched_user.avatar_id, 1);
    assert!(fetched_user.username.starts_with("Guest_"));
}

#[sqlx::test]
#[ignore = "requires tests/run-db.sh"]
async fn get_current_user_returns_not_found_for_missing_user(pool: PgPool) {
    let services = Services::new(pool);
    let non_existent_user_id = UserId::from_uuid(Uuid::new_v4());

    let result = services
        .user_service
        .get_current_user(non_existent_user_id)
        .await;

    assert!(matches!(result, Err(ApiError::NotFound("User"))));
}

#[sqlx::test]
#[ignore = "requires tests/run-db.sh"]
async fn update_profile_updates_both_fields(pool: PgPool) {
    let services = Services::new(pool);
    let user_id = create_user(&services.user_service.pool).await;

    let request: UpdateProfileRequest = UpdateProfileRequest {
        username: Some("NEW_USERNAME".to_string()),
        avatar_id: Some(2),
    };

    let updated_user = services
        .user_service
        .update_profile(user_id, request)
        .await
        .unwrap();

    assert_eq!(updated_user.user_id, user_id);
    assert_eq!(updated_user.username, "NEW_USERNAME".to_string());
    assert_eq!(updated_user.avatar_id, 2);
}

#[sqlx::test]
#[ignore = "requires tests/run-db.sh"]
async fn update_profile_rejects_invalid_username(pool: PgPool) {
    let services = Services::new(pool);
    let user_id = create_user(&services.user_service.pool).await;

    let request: UpdateProfileRequest = UpdateProfileRequest {
        username: Some("IN%V!(D USER!@ME123".to_string()),
        avatar_id: None,
    };

    let result = services.user_service.update_profile(user_id, request).await;

    assert!(matches!(
        result,
        Err(ApiError::InvalidUsername(UsernameError::InvalidCharacters))
    ))
}

#[sqlx::test]
#[ignore = "requires tests/run-db.sh"]
async fn update_profile_rejects_invalid_avatar(pool: PgPool) {
    let services = Services::new(pool);
    let user_id = create_user(&services.user_service.pool).await;

    let request: UpdateProfileRequest = UpdateProfileRequest {
        username: None,
        avatar_id: Some(100),
    };

    let result = services.user_service.update_profile(user_id, request).await;

    assert!(matches!(
        result,
        Err(ApiError::InvalidAvatar(InvalidAvatarId(100)))
    ))
}

#[sqlx::test]
#[ignore = "requires tests/run-db.sh"]
async fn update_profile_rejects_taken_username(pool: PgPool) {
    let services = Services::new(pool);
    let user_id = create_user(&services.user_service.pool).await;

    let second_user_id = create_user(&services.user_service.pool).await;

    let request: UpdateProfileRequest = UpdateProfileRequest {
        username: Some("NEW_USERNAME".to_string()),
        avatar_id: Some(2),
    };

    services
        .user_service
        .update_profile(user_id, request)
        .await
        .unwrap();

    let second_request: UpdateProfileRequest = UpdateProfileRequest {
        username: Some("NEW_USERNAME".to_string()),
        avatar_id: None,
    };

    let result = services
        .user_service
        .update_profile(second_user_id, second_request)
        .await;

    assert!(matches!(result, Err(ApiError::UsernameTaken)))
}

#[sqlx::test]
#[ignore = "requires tests/run-db.sh"]
async fn update_profile_returns_not_found_for_missing_user(pool: PgPool) {
    let services = Services::new(pool);
    let non_existent_user_id = UserId::from_uuid(Uuid::new_v4());

    let request: UpdateProfileRequest = UpdateProfileRequest {
        username: None,
        avatar_id: Some(2),
    };

    let result = services
        .user_service
        .update_profile(non_existent_user_id, request)
        .await;

    assert!(matches!(result, Err(ApiError::NotFound("User"))))
}

#[sqlx::test]
#[ignore = "requires tests/run-db.sh"]
async fn update_profile_preserves_profile_on_validation_failure(pool: PgPool) {
    let services = Services::new(pool);
    let user_id = create_user(&services.user_service.pool).await;

    let request: UpdateProfileRequest = UpdateProfileRequest {
        username: Some("!^&!@#&^".to_string()),
        avatar_id: Some(2),
    };

    let result = services.user_service.update_profile(user_id, request).await;

    assert!(result.is_err());

    let fetched_user = services
        .user_service
        .get_current_user(user_id)
        .await
        .unwrap();

    assert_eq!(fetched_user.user_id, user_id);
    assert_eq!(fetched_user.avatar_id, 1);
    assert!(fetched_user.username.starts_with("Guest_"));
}
