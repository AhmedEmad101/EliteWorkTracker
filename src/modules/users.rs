use axum::{extract::State, http::StatusCode, Json};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};
use std::collections::HashSet;

#[derive(Debug, Serialize, FromRow)]
pub struct UserSummary {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub is_active: bool,
    pub manager_id: Option<i64>,
    pub manager_name: Option<String>,
    pub roles: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct BulkAssignManagerRequest {
    pub user_ids: Vec<i64>,
    pub manager_id: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct BulkAssignManagerResponse {
    pub updated_count: u64,
    pub manager_id: Option<i64>,
}

pub async fn list_users(
    State(pool): State<PgPool>,
) -> Result<Json<Vec<UserSummary>>, (StatusCode, String)> {
    let rows = sqlx::query_as::<_, UserSummary>(
        r#"
        SELECT
            u.id,
            u.name,
            u.email,
            u.is_active,
            u.manager_id,
            m.name AS manager_name,
            COALESCE(
                ARRAY_AGG(DISTINCT r.name) FILTER (WHERE r.name IS NOT NULL),
                '{}'
            ) AS roles
        FROM users u
        LEFT JOIN users m ON m.id = u.manager_id
        LEFT JOIN model_has_roles mhr ON mhr.user_id = u.id
        LEFT JOIN roles r ON r.id = mhr.role_id
        GROUP BY u.id, u.name, u.email, u.is_active, u.manager_id, m.name
        ORDER BY u.id ASC
        "#,
    )
        .fetch_all(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(rows))
}

async fn would_create_cycle(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    employee_id: i64,
    proposed_manager_id: i64,
) -> Result<bool, sqlx::Error> {
    if employee_id == proposed_manager_id {
        return Ok(true);
    }

    let mut visited = HashSet::new();
    let mut current: Option<i64> = Some(proposed_manager_id);

    while let Some(mgr_id) = current {
        if mgr_id == employee_id {
            return Ok(true);
        }
        if !visited.insert(mgr_id) {
            return Ok(true);
        }
        current = sqlx::query_scalar::<_, Option<i64>>(
            "SELECT manager_id FROM users WHERE id = $1",
        )
            .bind(mgr_id)
            .fetch_optional(&mut **tx)
            .await?
            .flatten();
    }

    Ok(false)
}

pub async fn bulk_assign_manager(
    State(pool): State<PgPool>,
    Json(payload): Json<BulkAssignManagerRequest>,
) -> Result<Json<BulkAssignManagerResponse>, (StatusCode, String)> {
    if payload.user_ids.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "user_ids cannot be empty".into()));
    }

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if let Some(mgr_id) = payload.manager_id {
        let manager_exists = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM users WHERE id = $1)",
        )
            .bind(mgr_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

        if !manager_exists {
            return Err((StatusCode::NOT_FOUND, "Target manager not found".into()));
        }

        for &uid in &payload.user_ids {
            if would_create_cycle(&mut tx, uid, mgr_id)
                .await
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
            {
                return Err((
                    StatusCode::CONFLICT,
                    format!("Assigning manager {mgr_id} to user {uid} would create a hierarchy cycle"),
                ));
            }
        }
    }

    let result = sqlx::query(
        r#"
        UPDATE users
        SET manager_id = $1
        WHERE id = ANY($2)
        "#,
    )
        .bind(payload.manager_id)
        .bind(&payload.user_ids)
        .execute(&mut *tx)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(BulkAssignManagerResponse {
        updated_count: result.rows_affected(),
        manager_id: payload.manager_id,
    }))
}