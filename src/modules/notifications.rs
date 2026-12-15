use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};

#[derive(Debug, Serialize, FromRow)]
pub struct TaskNotification {
    pub id: i64,
    pub recipient_user_id: i64,
    pub actor_user_id: Option<i64>,
    pub task_id: i64,
    pub event_type: String,
    pub message: String,
    pub is_read: bool,
}

#[derive(Debug, Deserialize)]
pub struct ProofDecisionInput {
    pub decision: String, // "approve" | "reject"
    pub comment: Option<String>,
    pub actor_user_id: Option<i64>,
}

pub async fn notify_direct_manager(
    pool: &PgPool,
    assignee_id: Option<i64>,
    actor_user_id: Option<i64>,
    task_id: i64,
    event_type: &str,
    message: &str,
) -> Result<(), sqlx::Error> {
    let Some(emp_id) = assignee_id else {
        return Ok(());
    };

    let manager_id: Option<i64> = sqlx::query_scalar::<_, Option<i64>>(
        "SELECT manager_id FROM users WHERE id = $1",
    )
        .bind(emp_id)
        .fetch_optional(pool)
        .await?
        .flatten();

    let Some(mgr_id) = manager_id else {
        return Ok(());
    };

    if actor_user_id == Some(mgr_id) {
        return Ok(());
    }

    sqlx::query(
        r#"
        INSERT INTO task_notifications (recipient_user_id, actor_user_id, task_id, event_type, message)
        VALUES ($1, $2, $3, $4, $5)
        "#,
    )
        .bind(mgr_id)
        .bind(actor_user_id)
        .bind(task_id)
        .bind(event_type)
        .bind(message)
        .execute(pool)
        .await?;

    Ok(())
}

pub async fn list_notifications(
    State(pool): State<PgPool>,
) -> Result<Json<Vec<TaskNotification>>, (StatusCode, String)> {
    let rows = sqlx::query_as::<_, TaskNotification>(
        r#"
        SELECT id, recipient_user_id, actor_user_id, task_id, event_type, message, is_read
        FROM task_notifications
        ORDER BY id DESC
        LIMIT 50
        "#,
    )
        .fetch_all(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(rows))
}

pub async fn mark_notification_read(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<StatusCode, (StatusCode, String)> {
    let res = sqlx::query("UPDATE task_notifications SET is_read = TRUE WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if res.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, "Notification not found".into()));
    }
    Ok(StatusCode::NO_CONTENT)
}