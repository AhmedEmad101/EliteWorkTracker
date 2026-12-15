use thiserror::Error;

#[derive(Debug, Error)]
pub enum DbError {
    #[error("Missing or invalid database configuration: {0}")]
    Config(String),

    #[error("Database error: {0}")]
    Sqlx(#[from] sqlx::Error),
}