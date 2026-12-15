use sqlx::PgPool;

pub async fn user_has_permission(
    pool: &PgPool,
    user_id: i64,
    permission_name: &str,
) -> Result<bool, sqlx::Error> {
    let row: (bool,) = sqlx::query_as(
        r#"
        SELECT EXISTS (
            SELECT 1
            FROM model_has_roles mhr
            JOIN role_has_permissions rhp ON rhp.role_id = mhr.role_id
            JOIN permissions p ON p.id = rhp.permission_id
            JOIN users u ON u.id = mhr.user_id
            WHERE mhr.user_id = $1
              AND u.is_active = TRUE
              AND p.name = $2
        )
        "#,
    )
        .bind(user_id)
        .bind(permission_name)
        .fetch_one(pool)
        .await?;

    Ok(row.0)
}