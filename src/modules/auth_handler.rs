use argon2::{Argon2, PasswordHash, PasswordVerifier};
use axum::{extract::State, http::StatusCode, Json};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
    #[serde(default)]
    pub remember: bool,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub user_id: i64,
    pub name: String,
    pub email: String,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
    pub token: String,
}

#[derive(Debug, FromRow)]
struct AuthUserRow {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub password_hash: String,
    pub is_active: bool,
}

async fn find_user_by_email(
    pool: &PgPool,
    email: &str,
) -> Result<Option<AuthUserRow>, sqlx::Error> {
    sqlx::query_as::<_, AuthUserRow>(
        r#"
        SELECT id, name, email, password_hash, is_active
        FROM users
        WHERE LOWER(email) = LOWER($1)
        "#,
    )
        .bind(email.trim())
        .fetch_optional(pool)
        .await
}

async fn fetch_user_roles(pool: &PgPool, user_id: i64) -> Result<Vec<String>, sqlx::Error> {
    let rows: Vec<(String,)> = sqlx::query_as(
        r#"
        SELECT r.name
        FROM model_has_roles mhr
        JOIN roles r ON r.id = mhr.role_id
        WHERE mhr.user_id = $1
        ORDER BY r.name ASC
        "#,
    )
        .bind(user_id)
        .fetch_all(pool)
        .await?;

    Ok(rows.into_iter().map(|(name,)| name).collect())
}

async fn fetch_user_permissions(pool: &PgPool, user_id: i64) -> Result<Vec<String>, sqlx::Error> {
    let rows: Vec<(String,)> = sqlx::query_as(
        r#"
        SELECT DISTINCT p.name
        FROM model_has_roles mhr
        JOIN role_has_permissions rhp ON rhp.role_id = mhr.role_id
        JOIN permissions p ON p.id = rhp.permission_id
        WHERE mhr.user_id = $1
        ORDER BY p.name ASC
        "#,
    )
        .bind(user_id)
        .fetch_all(pool)
        .await?;

    Ok(rows.into_iter().map(|(name,)| name).collect())
}

fn verify_password(plain_password: &str, stored_hash: &str) -> Result<bool, argon2::password_hash::Error> {
    let parsed_hash = PasswordHash::new(stored_hash)?;
    Ok(Argon2::default()
        .verify_password(plain_password.as_bytes(), &parsed_hash)
        .is_ok())
}

pub async fn login(
    State(pool): State<PgPool>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, (StatusCode, String)> {
    if payload.email.trim().is_empty() || payload.password.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "Email and password are required.".into(),
        ));
    }

    let user = find_user_by_email(&pool, &payload.email)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let Some(user) = user else {
        return Err((StatusCode::UNAUTHORIZED, "Invalid credentials.".into()));
    };

    if !user.is_active {
        return Err((StatusCode::FORBIDDEN, "Account is inactive.".into()));
    }

    let valid = verify_password(&payload.password, &user.password_hash)
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Invalid stored password hash format.".into()))?;

    if !valid {
        return Err((StatusCode::UNAUTHORIZED, "Invalid credentials.".into()));
    }

    let roles = fetch_user_roles(&pool, user.id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let permissions = fetch_user_permissions(&pool, user.id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // Replace with a signed JWT or opaque session token stored in Redis/DB for production sessions
    let token = format!("ewt_session_{}_{}", user.id, uuid::Uuid::new_v4());

    Ok(Json(LoginResponse {
        user_id: user.id,
        name: user.name,
        email: user.email,
        roles,
        permissions,
        token,
    }))
}