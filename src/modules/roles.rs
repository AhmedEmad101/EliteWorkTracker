use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};

#[derive(Debug, Serialize, FromRow)]
pub struct PermissionItem {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct RoleWithPermissions {
    pub id: i64,
    pub name: String,
    pub permissions: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpsertRoleInput {
    pub name: String,
    pub permissions: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
pub struct SyncUserRolesInput {
    pub roles: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct UserRolesResponse {
    pub user_id: i64,
    pub roles: Vec<String>,
}

async fn fetch_role_permissions(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    role_id: i64,
) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar::<_, String>(
        r#"
        SELECT p.name
        FROM role_has_permissions rhp
        JOIN permissions p ON p.id = rhp.permission_id
        WHERE rhp.role_id = $1
        ORDER BY p.name ASC
        "#,
    )
        .bind(role_id)
        .fetch_all(&mut **tx)
        .await
}

async fn sync_permissions_for_role(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    role_id: i64,
    perm_names: &[String],
) -> Result<(), (StatusCode, String)> {
    sqlx::query("DELETE FROM role_has_permissions WHERE role_id = $1")
        .bind(role_id)
        .execute(&mut **tx)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    for perm_name in perm_names {
        let trimmed = perm_name.trim();
        if trimmed.is_empty() {
            continue;
        }
        let perm_id: i64 = sqlx::query_scalar(
            r#"
            INSERT INTO permissions (name)
            VALUES ($1)
            ON CONFLICT (name) DO UPDATE SET name = EXCLUDED.name
            RETURNING id
            "#,
        )
            .bind(trimmed)
            .fetch_one(&mut **tx)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

        sqlx::query(
            r#"
            INSERT INTO role_has_permissions (role_id, permission_id)
            VALUES ($1, $2)
            ON CONFLICT DO NOTHING
            "#,
        )
            .bind(role_id)
            .bind(perm_id)
            .execute(&mut **tx)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    }

    Ok(())
}

pub async fn list_permissions(
    State(pool): State<PgPool>,
) -> Result<Json<Vec<PermissionItem>>, (StatusCode, String)> {
    let rows = sqlx::query_as::<_, PermissionItem>(
        "SELECT id, name FROM permissions ORDER BY name ASC",
    )
        .fetch_all(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(rows))
}

pub async fn list_roles(
    State(pool): State<PgPool>,
) -> Result<Json<Vec<RoleWithPermissions>>, (StatusCode, String)> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    #[derive(FromRow)]
    struct RoleRow {
        id: i64,
        name: String,
    }

    let role_rows = sqlx::query_as::<_, RoleRow>("SELECT id, name FROM roles ORDER BY id ASC")
        .fetch_all(&mut *tx)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let mut result = Vec::with_capacity(role_rows.len());
    for r in role_rows {
        let permissions = fetch_role_permissions(&mut tx, r.id)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        result.push(RoleWithPermissions {
            id: r.id,
            name: r.name,
            permissions,
        });
    }

    tx.commit()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(result))
}

pub async fn create_role(
    State(pool): State<PgPool>,
    Json(input): Json<UpsertRoleInput>,
) -> Result<(StatusCode, Json<RoleWithPermissions>), (StatusCode, String)> {
    let name = input.name.trim().to_lowercase();
    if name.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Role name is required".into()));
    }

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let role_id: i64 = sqlx::query_scalar(
        "INSERT INTO roles (name) VALUES ($1) RETURNING id",
    )
        .bind(&name)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| {
            if e.to_string().contains("duplicate key") || e.to_string().contains("unique") {
                (StatusCode::CONFLICT, format!("Role '{name}' already exists"))
            } else {
                (StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
            }
        })?;

    if let Some(perms) = &input.permissions {
        sync_permissions_for_role(&mut tx, role_id, perms).await?;
    }

    let permissions = fetch_role_permissions(&mut tx, role_id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok((
        StatusCode::CREATED,
        Json(RoleWithPermissions {
            id: role_id,
            name,
            permissions,
        }),
    ))
}

pub async fn update_role(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(input): Json<UpsertRoleInput>,
) -> Result<Json<RoleWithPermissions>, (StatusCode, String)> {
    let name = input.name.trim().to_lowercase();
    if name.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Role name is required".into()));
    }

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM roles WHERE id = $1)")
        .bind(id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if !exists {
        return Err((StatusCode::NOT_FOUND, "Role not found".into()));
    }

    sqlx::query("UPDATE roles SET name = $2 WHERE id = $1")
        .bind(id)
        .bind(&name)
        .execute(&mut *tx)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if let Some(perms) = &input.permissions {
        sync_permissions_for_role(&mut tx, id, perms).await?;
    }

    let permissions = fetch_role_permissions(&mut tx, id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(RoleWithPermissions {
        id,
        name,
        permissions,
    }))
}

pub async fn delete_role(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<StatusCode, (StatusCode, String)> {
    let res = sqlx::query("DELETE FROM roles WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if res.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, "Role not found".into()));
    }
    Ok(StatusCode::NO_CONTENT)
}

pub async fn sync_user_roles(
    State(pool): State<PgPool>,
    Path(user_id): Path<i64>,
    Json(input): Json<SyncUserRolesInput>,
) -> Result<Json<UserRolesResponse>, (StatusCode, String)> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let user_exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM users WHERE id = $1)")
        .bind(user_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if !user_exists {
        return Err((StatusCode::NOT_FOUND, "User not found".into()));
    }

    sqlx::query("DELETE FROM model_has_roles WHERE user_id = $1")
        .bind(user_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let mut assigned = Vec::new();
    for role_name in input.roles {
        let trimmed = role_name.trim().to_lowercase();
        if trimmed.is_empty() {
            continue;
        }
        let role_id: Option<i64> = sqlx::query_scalar("SELECT id FROM roles WHERE name = $1")
            .bind(&trimmed)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

        let Some(rid) = role_id else {
            return Err((StatusCode::BAD_REQUEST, format!("Unknown role: {trimmed}")));
        };

        sqlx::query(
            r#"
            INSERT INTO model_has_roles (role_id, user_id)
            VALUES ($1, $2)
            ON CONFLICT DO NOTHING
            "#,
        )
            .bind(rid)
            .bind(user_id)
            .execute(&mut *tx)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

        if !assigned.contains(&trimmed) {
            assigned.push(trimmed);
        }
    }

    tx.commit()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(UserRolesResponse {
        user_id,
        roles: assigned,
    }))
}