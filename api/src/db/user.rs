use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    db::error::DbError,
    domain::{
        ids::UserId,
        user::{AvatarId, User, Username},
    },
};

#[derive(Debug, sqlx::FromRow)]
struct UserRow {
    id: Uuid,
    username: String,
    avatar_id: i16,
}

impl TryFrom<UserRow> for User {
    type Error = DbError;

    fn try_from(row: UserRow) -> Result<Self, Self::Error> {
        let avatar_id = u8::try_from(row.avatar_id).map_err(|_| DbError::InvalidStoredData)?;

        let avatar_id = AvatarId::new(avatar_id).map_err(|_| DbError::InvalidStoredData)?;

        Ok(Self::new(
            UserId::from_uuid(row.id),
            Username::new(row.username).map_err(|_| DbError::InvalidStoredData)?,
            avatar_id,
        ))
    }
}

pub async fn find_by_id(pool: &PgPool, user_id: UserId) -> Result<Option<User>, DbError> {
    let row = sqlx::query_as::<_, UserRow>(
        r#"
        SELECT id, username, avatar_id
        FROM public.users
        WHERE id = $1
        "#,
    )
    .bind(user_id.as_uuid())
    .fetch_optional(pool)
    .await?;

    row.map(User::try_from).transpose()
}

pub async fn update_profile(
    pool: &PgPool,
    user_id: UserId,
    username: Option<Username>,
    avatar_id: Option<AvatarId>,
) -> Result<User, DbError> {
    let row = sqlx::query_as::<_, UserRow>(
        r#"
        UPDATE public.users
        SET
            username = COALESCE($1, username),
            avatar_id = COALESCE($2, avatar_id)
        WHERE id = $3
        RETURNING id, username, avatar_id
        "#,
    )
    .bind(username.as_ref().map(Username::as_str))
    .bind(avatar_id.map(|id| i16::from(id.value())))
    .bind(user_id.as_uuid())
    .fetch_one(pool)
    .await?;

    User::try_from(row)
}
