use std::env;
use crate::db::errors::DbError;

#[derive(Debug, Clone)]
pub struct DbConfig {
    pub database_url: String,
    pub max_connections: u32,
}

impl DbConfig {
    pub fn from_env() -> Result<Self, DbError> {
        dotenvy::dotenv().ok();

        let database_url = env::var("DATABASE_URL")
            .map_err(|_| DbError::Config("DATABASE_URL must be set in .env".into()))?;

        let max_connections = env::var("DB_MAX_CONNECTIONS")
            .unwrap_or_else(|_| "10".into())
            .parse::<u32>()
            .map_err(|_| DbError::Config("DB_MAX_CONNECTIONS must be a positive integer".into()))?;

        Ok(Self {
            database_url,
            max_connections,
        })
    }
}