
use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};

use crate::auth::rbac::user_has_permission;

#[derive(Debug, Serialize, FromRow)]
pub struct Project {
    pub id: i64,
    pub owner_id: i64,
    pub title: String,
    pub description: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateProjectInput {
    pub actor_user_id: i64,
    pub title: String,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProjectInput {
    pub actor_user_id: i64,
    pub title: String,
    pub description: Option<String>,
}

// --- Repository Layer (SQLx queries) ---
pub async fn repo_list_projects(pool: &PgPool) -> Result<Vec<Project>, sqlx::Error> {
    sqlx::query_as::<_, Project>(
        "SELECT id, owner_id, title, description FROM projects ORDER BY id DESC",
    )
        .fetch_all(pool)
        .await
}

pub async fn repo_create_project(
    pool: &PgPool,
    owner_id: i64,
    title: &str,
    description: &str,
) -> Result<Project, sqlx::Error> {
    sqlx::query_as::<_, Project>(
        r#"
        INSERT INTO projects (owner_id, title, description)
        VALUES ($1, $2, $3)
        RETURNING id, owner_id, title, description
        "#,
    )
        .bind(owner_id)
        .bind(title)
        .bind(description)
        .fetch_one(pool)
        .await
}

pub async fn repo_update_project(
    pool: &PgPool,
    id: i64,
    title: &str,
    description: &str,
) -> Result<Option<Project>, sqlx::Error> {
    sqlx::query_as::<_, Project>(
        r#"
        UPDATE projects
        SET title = $2, description = $3
        WHERE id = $1
        RETURNING id, owner_id, title, description
        "#,
    )
        .bind(id)
        .bind(title)
        .bind(description)
        .fetch_optional(pool)
        .await
}

pub async fn repo_delete_project(pool: &PgPool, id: i64) -> Result<u64, sqlx::Error> {
    let res = sqlx::query("DELETE FROM projects WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected())
}

// --- HTTP Handlers (Permission check + CRUD) ---
pub async fn list_projects(
    State(pool): State<PgPool>,
) -> Result<Json<Vec<Project>>, (StatusCode, String)> {
    repo_list_projects(&pool)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}

pub async fn create_project(
    State(pool): State<PgPool>,
    Json(input): Json<CreateProjectInput>,
) -> Result<(StatusCode, Json<Project>), (StatusCode, String)> {
    let allowed = user_has_permission(&pool, input.actor_user_id, "projects.create")
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if !allowed {
        return Err((StatusCode::FORBIDDEN, "Missing permission: projects.create".into()));
    }

    let project = repo_create_project(
        &pool,
        input.actor_user_id,
        &input.title,
        input.description.as_deref().unwrap_or(""),
    )
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok((StatusCode::CREATED, Json(project)))
}

pub async fn update_project(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(input): Json<UpdateProjectInput>,
) -> Result<Json<Project>, (StatusCode, String)> {
    let allowed = user_has_permission(&pool, input.actor_user_id, "projects.update")
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if !allowed {
        return Err((StatusCode::FORBIDDEN, "Missing permission: projects.update".into()));
    }

    let updated = repo_update_project(
        &pool,
        id,
        &input.title,
        input.description.as_deref().unwrap_or(""),
    )
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    match updated {
        Some(p) => Ok(Json(p)),
        None => Err((StatusCode::NOT_FOUND, "Project not found".into())),
    }
}

pub async fn delete_project(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<StatusCode, (StatusCode, String)> {
    let rows = repo_delete_project(&pool, id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if rows == 0 {
        return Err((StatusCode::NOT_FOUND, "Project not found".into()));
    }
    Ok(StatusCode::NO_CONTENT)
}