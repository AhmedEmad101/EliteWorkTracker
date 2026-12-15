use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};
use std::path::PathBuf;
use tokio::fs;
use tokio::io::AsyncWriteExt;
use uuid::Uuid;

use crate::auth::rbac::user_has_permission;
use crate::modules::notifications::notify_direct_manager;

#[derive(Debug, Serialize, FromRow)]
pub struct Task {
    pub id: i64,
    pub project_id: i64,
    pub assignee_id: Option<i64>,
    pub title: String,
    pub status: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateTaskInput {
    pub actor_user_id: Option<i64>,
    pub project_id: i64,
    pub assignee_id: Option<i64>,
    pub title: String,
    pub status: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTaskInput {
    pub actor_user_id: Option<i64>,
    pub project_id: Option<i64>,
    pub assignee_id: Option<i64>,
    pub title: Option<String>,
    pub status: Option<String>,
}

pub async fn repo_list_tasks(pool: &PgPool) -> Result<Vec<Task>, sqlx::Error> {
    sqlx::query_as::<_, Task>(
        r#"
        SELECT id, project_id, assignee_id, title, status
        FROM public.tasks
        ORDER BY id DESC
        "#,
    )
        .fetch_all(pool)
        .await
}

pub async fn repo_create_task(
    pool: &PgPool,
    project_id: i64,
    assignee_id: Option<i64>,
    title: &str,
    status: &str,
) -> Result<Task, sqlx::Error> {
    sqlx::query_as::<_, Task>(
        r#"
        INSERT INTO public.tasks (project_id, assignee_id, title, status)
        VALUES ($1, $2, $3, $4)
        RETURNING id, project_id, assignee_id, title, status
        "#,
    )
        .bind(project_id)
        .bind(assignee_id)
        .bind(title)
        .bind(status)
        .fetch_one(pool)
        .await
}

pub async fn repo_update_task(
    pool: &PgPool,
    id: i64,
    project_id: i64,
    assignee_id: Option<i64>,
    title: &str,
    status: &str,
) -> Result<Option<Task>, sqlx::Error> {
    sqlx::query_as::<_, Task>(
        r#"
        UPDATE public.tasks
        SET project_id = $2,
            assignee_id = $3,
            title = $4,
            status = $5
        WHERE id = $1
        RETURNING id, project_id, assignee_id, title, status
        "#,
    )
        .bind(id)
        .bind(project_id)
        .bind(assignee_id)
        .bind(title)
        .bind(status)
        .fetch_optional(pool)
        .await
}

pub async fn repo_delete_task(pool: &PgPool, id: i64) -> Result<u64, sqlx::Error> {
    let res = sqlx::query("DELETE FROM public.tasks WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected())
}

pub async fn list_tasks(
    State(pool): State<PgPool>,
) -> Result<Json<Vec<Task>>, (StatusCode, String)> {
    repo_list_tasks(&pool)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}

pub async fn create_task(
    State(pool): State<PgPool>,
    Json(input): Json<CreateTaskInput>,
) -> Result<(StatusCode, Json<Task>), (StatusCode, String)> {
    if let Some(actor_id) = input.actor_user_id {
        let allowed = user_has_permission(&pool, actor_id, "tasks.create")
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        if !allowed {
            return Err((StatusCode::FORBIDDEN, "Missing permission: tasks.create".into()));
        }
    }

    let task = repo_create_task(
        &pool,
        input.project_id,
        input.assignee_id.or(input.actor_user_id),
        &input.title,
        input.status.as_deref().unwrap_or("todo"),
    )
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok((StatusCode::CREATED, Json(task)))
}

pub async fn update_task(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(input): Json<UpdateTaskInput>,
) -> Result<Json<Task>, (StatusCode, String)> {
    if let Some(actor_id) = input.actor_user_id {
        let allowed = user_has_permission(&pool, actor_id, "tasks.update")
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        if !allowed {
            return Err((StatusCode::FORBIDDEN, "Missing permission: tasks.update".into()));
        }
    }

    let existing = sqlx::query_as::<_, Task>(
        "SELECT id, project_id, assignee_id, title, status FROM public.tasks WHERE id = $1",
    )
        .bind(id)
        .fetch_optional(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let Some(current) = existing else {
        return Err((StatusCode::NOT_FOUND, "Task not found".into()));
    };

    let updated = repo_update_task(
        &pool,
        id,
        input.project_id.unwrap_or(current.project_id),
        input.assignee_id.or(current.assignee_id),
        input.title.as_deref().unwrap_or(&current.title),
        input.status.as_deref().unwrap_or(&current.status),
    )
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    match updated {
        Some(t) => Ok(Json(t)),
        None => Err((StatusCode::NOT_FOUND, "Task not found".into())),
    }
}

pub async fn delete_task(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<StatusCode, (StatusCode, String)> {
    let rows = repo_delete_task(&pool, id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if rows == 0 {
        return Err((StatusCode::NOT_FOUND, "Task not found".into()));
    }
    Ok(StatusCode::NO_CONTENT)
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Todo,
    InProgress,
    PendingReview,
    Closed,
}

impl TaskStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            TaskStatus::Todo => "todo",
            TaskStatus::InProgress => "in_progress",
            TaskStatus::PendingReview => "pending_review",
            TaskStatus::Closed => "closed",
        }
    }
}
#[derive(Debug, Deserialize)]
pub struct EvidenceJsonInput {
    pub comment: Option<String>,
    pub actor_user_id: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct ReviewDecisionInput {
    pub decision: String, // "approve" | "reject"
    pub comment: Option<String>,
    pub actor_user_id: Option<i64>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct TaskEvidenceRecord {
    pub id: i64,
    pub task_id: i64,
    pub file_path: Option<String>,
    pub comment: String,
    pub review_status: String,
}

pub async fn submit_task_evidence(
    State(pool): State<PgPool>,
    Path(task_id): Path<i64>,
    multipart_or_json: Result<Multipart, axum::extract::rejection::MultipartRejection>,
) -> Result<(StatusCode, Json<TaskEvidenceRecord>), (StatusCode, String)> {
    let mut comment = String::new();
    let mut actor_user_id: Option<i64> = None;
    let mut saved_file_path: Option<String> = None;

    match multipart_or_json {
        Ok(mut multipart) => {
            while let Some(field) = multipart
                .next_field()
                .await
                .map_err(|e| (StatusCode::BAD_REQUEST, format!("Multipart error: {e}")))?
            {
                let name = field.name().unwrap_or("").to_string();
                if name == "comment" {
                    comment = field
                        .text()
                        .await
                        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?
                        .trim()
                        .to_string();
                } else if name == "actor_user_id" {
                    let raw = field
                        .text()
                        .await
                        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
                    actor_user_id = raw.trim().parse::<i64>().ok();
                } else if name == "file" {
                    let orig_name = field.file_name().unwrap_or("evidence.bin").to_string();
                    let bytes = field
                        .bytes()
                        .await
                        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
                    if !bytes.is_empty() {
                        let upload_dir = PathBuf::from("public/uploads/evidence");
                        fs::create_dir_all(&upload_dir)
                            .await
                            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

                        let safe_ext = orig_name
                            .rsplit('.')
                            .next()
                            .filter(|ext| ext.len() <= 8 && ext.chars().all(|c| c.is_ascii_alphanumeric()))
                            .unwrap_or("bin");
                        let filename = format!("task_{task_id}_{}.{}", Uuid::new_v4(), safe_ext);
                        let disk_path = upload_dir.join(&filename);

                        let mut file = fs::File::create(&disk_path)
                            .await
                            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
                        file.write_all(&bytes)
                            .await
                            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

                        saved_file_path = Some(format!("/uploads/evidence/{filename}"));
                    }
                }
            }
        }
        Err(_) => {
            return Err((
                StatusCode::BAD_REQUEST,
                "Expected multipart/form-data for proof submission".into(),
            ));
        }
    }

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    #[derive(FromRow)]
    struct TaskAssigneeRow {
        title: String,
        assignee_id: Option<i64>,
    }

    let task_opt: Option<TaskAssigneeRow> = sqlx::query_as::<_, TaskAssigneeRow>(
        "SELECT title, assignee_id FROM tasks WHERE id = $1",
    )
        .bind(task_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let Some(task_row) = task_opt else {
        return Err((StatusCode::NOT_FOUND, "Task not found".into()));
    };

    let evidence = sqlx::query_as::<_, TaskEvidenceRecord>(
        r#"
        INSERT INTO task_evidence (task_id, submitted_by, file_path, comment, review_status)
        VALUES ($1, $2, $3, $4, 'pending')
        RETURNING id, task_id, file_path, comment, review_status
        "#,
    )
        .bind(task_id)
        .bind(actor_user_id)
        .bind(&saved_file_path)
        .bind(&comment)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    sqlx::query("UPDATE tasks SET status = 'pending_review', updated_at = NOW() WHERE id = $1")
        .bind(task_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let msg = if comment.is_empty() {
        format!("Proof submitted for task \"{}\".", task_row.title)
    } else {
        format!("Proof submitted for task \"{}\": {}", task_row.title, comment)
    };
    let notify_target = task_row.assignee_id.or(actor_user_id);
    let _ = notify_direct_manager(
        &pool,
        notify_target,
        actor_user_id,
        task_id,
        "proof_submitted",
        &msg,
    )
        .await;

    Ok((StatusCode::CREATED, Json(evidence)))
}

pub async fn submit_task_evidence_json(
    State(pool): State<PgPool>,
    Path(task_id): Path<i64>,
    Json(input): Json<EvidenceJsonInput>,
) -> Result<(StatusCode, Json<TaskEvidenceRecord>), (StatusCode, String)> {
    let comment = input.comment.unwrap_or_default().trim().to_string();

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    #[derive(FromRow)]
    struct TaskAssigneeRow {
        title: String,
        assignee_id: Option<i64>,
    }

    let task_opt: Option<TaskAssigneeRow> = sqlx::query_as::<_, TaskAssigneeRow>(
        "SELECT title, assignee_id FROM tasks WHERE id = $1",
    )
        .bind(task_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let Some(task_row) = task_opt else {
        return Err((StatusCode::NOT_FOUND, "Task not found".into()));
    };

    let evidence = sqlx::query_as::<_, TaskEvidenceRecord>(
        r#"
        INSERT INTO task_evidence (task_id, submitted_by, file_path, comment, review_status)
        VALUES ($1, $2, NULL, $3, 'pending')
        RETURNING id, task_id, file_path, comment, review_status
        "#,
    )
        .bind(task_id)
        .bind(input.actor_user_id)
        .bind(&comment)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    sqlx::query("UPDATE tasks SET status = 'pending_review', updated_at = NOW() WHERE id = $1")
        .bind(task_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let msg = if comment.is_empty() {
        format!("Proof submitted for task \"{}\".", task_row.title)
    } else {
        format!("Proof submitted for task \"{}\": {}", task_row.title, comment)
    };
    let notify_target = task_row.assignee_id.or(input.actor_user_id);
    let _ = notify_direct_manager(
        &pool,
        notify_target,
        input.actor_user_id,
        task_id,
        "proof_submitted",
        &msg,
    )
        .await;

    Ok((StatusCode::CREATED, Json(evidence)))
}

pub async fn review_task_proof(
    State(pool): State<PgPool>,
    Path(task_id): Path<i64>,
    Json(input): Json<ReviewDecisionInput>,
) -> Result<StatusCode, (StatusCode, String)> {
    let decision = input.decision.trim().to_lowercase();
    let comment = input.comment.unwrap_or_default().trim().to_string();

    let (next_status, ev_status, event_type) = match decision.as_str() {
        "approve" | "approved" | "close" => ("closed", "approved", "approved"),
        "reject" | "rejected" => ("in_progress", "rejected", "rejected"),
        _ => {
            return Err((
                StatusCode::BAD_REQUEST,
                "Decision must be 'approve' or 'reject'".into(),
            ))
        }
    };

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    #[derive(FromRow)]
    struct TaskInfo {
        title: String,
        assignee_id: Option<i64>,
    }

    let task_opt: Option<TaskInfo> =
        sqlx::query_as::<_, TaskInfo>("SELECT title, assignee_id FROM tasks WHERE id = $1")
            .bind(task_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let Some(task_info) = task_opt else {
        return Err((StatusCode::NOT_FOUND, "Task not found".into()));
    };

    sqlx::query(
        r#"
        UPDATE tasks
        SET status = $2, review_note = $3, updated_at = NOW()
        WHERE id = $1
        "#,
    )
        .bind(task_id)
        .bind(next_status)
        .bind(&comment)
        .execute(&mut *tx)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    sqlx::query(
        r#"
        UPDATE task_evidence
        SET review_status = $2, reviewed_by = $3, review_comment = $4, reviewed_at = NOW()
        WHERE id = (
            SELECT id FROM task_evidence WHERE task_id = $1 ORDER BY id DESC LIMIT 1
        )
        "#,
    )
        .bind(task_id)
        .bind(ev_status)
        .bind(input.actor_user_id)
        .bind(&comment)
        .execute(&mut *tx)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let msg = if comment.is_empty() {
        format!(
            "Task \"{}\" marked {} ({}).",
            task_info.title, next_status, event_type
        )
    } else {
        format!(
            "Task \"{}\" marked {}: {}",
            task_info.title, next_status, comment
        )
    };
    let _ = notify_direct_manager(
        &pool,
        task_info.assignee_id,
        input.actor_user_id,
        task_id,
        event_type,
        &msg,
    )
        .await;

    Ok(StatusCode::NO_CONTENT)
}