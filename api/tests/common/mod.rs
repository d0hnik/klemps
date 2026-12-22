use klemps_api::domain::ids::UserId;
use sqlx::PgPool;
use uuid::Uuid;

pub(crate) async fn create_user(pool: &PgPool) -> UserId {
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO auth.users (id, is_anonymous) VALUES ($1, true)")
        .bind(id)
        .execute(pool)
        .await
        .unwrap();
    UserId::from_uuid(id)
}
