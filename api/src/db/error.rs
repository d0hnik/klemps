#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DbError {
    NotFound,
    Conflict,
    InvalidStoredData,
    DatabaseUnavailable,
    Unexpected,
}

impl From<sqlx::Error> for DbError {
    fn from(value: sqlx::Error) -> Self {
        match value {
            sqlx::Error::RowNotFound => Self::NotFound,

            sqlx::Error::Database(error) if error.is_unique_violation() => Self::Conflict,

            sqlx::Error::PoolTimedOut
            | sqlx::Error::PoolClosed
            | sqlx::Error::Io(_)
            | sqlx::Error::Tls(_) => Self::DatabaseUnavailable,

            sqlx::Error::ColumnDecode { .. } | sqlx::Error::Decode(_) => Self::InvalidStoredData,

            _ => Self::Unexpected,
        }
    }
}
