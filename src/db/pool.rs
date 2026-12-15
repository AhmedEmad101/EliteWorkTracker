use sqlx::postgres::{PgPool, PgPoolOptions};
use crate::db::config::DbConfig;
use crate::db::errors::DbError;

pub type DbPool = PgPool;

pub async fn init_pool(config: &DbConfig) -> Result<DbPool, DbError> {
    let pool = PgPoolOptions::new()
        .max_connections(config.max_connections)
        .connect(&config.database_url)
        .await?;

    Ok(pool)
}

pub async fn test_connection(pool: &DbPool) -> Result<(), DbError> {
    sqlx::query("SELECT 1").execute(pool).await?;
    Ok(())
}