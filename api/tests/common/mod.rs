use klemps_api::{domain::ids::UserId, services::Services};
use sqlx::{PgPool, postgres::PgConnectOptions};
use uuid::Uuid;

pub(crate) async fn test_pool() -> PgPool {
    let socket = std::env::var("KLEMPS_TEST_SOCKET").expect("run bash tests/run-db.sh");
    let options = PgConnectOptions::new()
        .socket(socket)
        .port(5432)
        .username("klemps_test")
        .database("postgres");
    PgPool::connect_with(options).await.unwrap()
}

pub(crate) async fn create_user(pool: &PgPool) -> UserId {
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO auth.users (id, is_anonymous) VALUES ($1, true)")
        .bind(id)
        .execute(pool)
        .await
        .unwrap();
    UserId::from_uuid(id)
}

pub(crate) async fn test_services() -> Services {
    Services::new(test_pool().await)
}
