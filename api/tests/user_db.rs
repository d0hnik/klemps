use klemps_api::{
    db::{
        error::DbError,
        user::{find_by_id, update_profile},
    },
    domain::{
        ids::UserId,
        user::{AvatarId, User, Username},
    },
};
use sqlx::{PgPool, postgres::PgConnectOptions};
use uuid::Uuid;

async fn test_pool() -> PgPool {
    let socket = std::env::var("KLEMPS_TEST_SOCKET").expect("run bash tests/run-db.sh");
    let options = PgConnectOptions::new()
        .socket(socket)
        .port(5432)
        .username("klemps_test")
        .database("postgres");
    PgPool::connect_with(options).await.unwrap()
}

// Exercise the real profile creation trigger. Each test owns distinct users.
async fn create_user(pool: &PgPool) -> UserId {
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO auth.users (id, is_anonymous) VALUES ($1, true)")
        .bind(id)
        .execute(pool)
        .await
        .unwrap();
    UserId::from_uuid(id)
}

async fn load(pool: &PgPool, id: UserId) -> User {
    find_by_id(pool, id)
        .await
        .unwrap()
        .expect("profile missing")
}

#[actix_web::test]
#[ignore = "requires tests/run-db.sh"]
async fn finds_profile_created_by_trigger() {
    let pool = test_pool().await;
    let id = create_user(&pool).await;
    let user = load(&pool, id).await;
    assert_eq!(user.user_id(), id);
    assert!(user.username().as_str().starts_with("Guest_"));
    assert_eq!(user.avatar_id().value(), 1);
}

#[actix_web::test]
#[ignore = "requires tests/run-db.sh"]
async fn missing_profile_returns_none_on_lookup_and_not_found_on_update() {
    let pool = test_pool().await;
    let id = UserId::from_uuid(Uuid::new_v4());
    assert_eq!(find_by_id(&pool, id).await, Ok(None));
    assert_eq!(
        update_profile(&pool, id, None, Some(AvatarId::default())).await,
        Err(DbError::NotFound)
    );
}

#[actix_web::test]
#[ignore = "requires tests/run-db.sh"]
async fn partial_updates_preserve_omitted_fields_and_other_users() {
    let pool = test_pool().await;
    let id = create_user(&pool).await;
    let other_id = create_user(&pool).await;
    let other = load(&pool, other_id).await;
    let original = load(&pool, id).await;

    let avatar = AvatarId::new(3).unwrap();
    let updated = update_profile(&pool, id, None, Some(avatar)).await.unwrap();
    assert_eq!(updated.username(), original.username());
    assert_eq!(updated.avatar_id(), avatar);
    assert_eq!(load(&pool, id).await, updated);

    let name = Username::new("New_Name".to_owned()).unwrap();
    let renamed = update_profile(&pool, id, Some(name), None).await.unwrap();
    assert_eq!(renamed.username().as_str(), "New_Name");
    assert_eq!(renamed.avatar_id(), avatar);
    assert_eq!(load(&pool, id).await, renamed);
    assert_eq!(load(&pool, other_id).await, other);
}

#[actix_web::test]
#[ignore = "requires tests/run-db.sh"]
async fn updates_both_fields_and_returns_the_persisted_user() {
    let pool = test_pool().await;
    let id = create_user(&pool).await;
    let name = Username::new("Both_Fields".to_owned()).unwrap();
    let avatar = AvatarId::new(4).unwrap();
    let updated = update_profile(&pool, id, Some(name.clone()), Some(avatar))
        .await
        .unwrap();
    assert_eq!(updated, User::new(id, name, avatar));
    assert_eq!(load(&pool, id).await, updated);
}

#[actix_web::test]
#[ignore = "requires tests/run-db.sh"]
async fn case_insensitive_conflict_leaves_both_fields_unchanged() {
    let pool = test_pool().await;
    let owner = create_user(&pool).await;
    let id = create_user(&pool).await;
    let before = load(&pool, id).await;
    let taken = load(&pool, owner).await.username().as_str().to_lowercase();
    let name = Username::new(taken).unwrap();
    let avatar = AvatarId::new(2).unwrap();

    assert_eq!(
        update_profile(&pool, id, Some(name), Some(avatar)).await,
        Err(DbError::Conflict)
    );
    assert_eq!(load(&pool, id).await, before);
}

#[actix_web::test]
async fn closed_pool_is_unavailable_instead_of_a_missing_user() {
    let pool = PgPool::connect_lazy_with(PgConnectOptions::new());
    pool.close().await;
    let id = UserId::from_uuid(Uuid::new_v4());
    assert_eq!(
        find_by_id(&pool, id).await,
        Err(DbError::DatabaseUnavailable)
    );
    assert_eq!(
        update_profile(&pool, id, None, Some(AvatarId::default())).await,
        Err(DbError::DatabaseUnavailable)
    );
}
