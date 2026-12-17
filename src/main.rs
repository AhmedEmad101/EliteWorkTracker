mod auth;
mod db;
mod modules;

use axum::{
    routing::{delete, get, patch, post, put},
    Router,
};
use db::{init_pool, test_connection, DbConfig, DbError};
use modules::auth_handler::login;
use modules::notifications::{list_notifications, mark_notification_read};
use modules::projects::{create_project, delete_project, list_projects, update_project};
use modules::roles::{
    create_role, delete_role, list_permissions, list_roles, sync_user_roles, update_role,
};
use modules::tasks::{
    create_task, delete_task, list_tasks, review_task_proof, submit_task_evidence, update_task,
};
use modules::users::{bulk_assign_manager, list_users};
use std::net::SocketAddr;
use tower_http::services::{ServeDir, ServeFile};

#[tokio::main]
async fn main() -> Result<(), DbError> {
    let db_config = DbConfig::from_env()?;
    let pool = init_pool(&db_config).await?;
    test_connection(&pool).await?;

    // Equivalent to: php artisan migrate
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .map_err(|e| DbError::Config(format!("Migration failed: {e}")))?;

    let app = Router::new()
        // Page routes
        .route_service("/", ServeFile::new("public/projects.html"))
        .route_service("/projects", ServeFile::new("public/projects.html"))
        .route_service("/tasks", ServeFile::new("public/tasks.html"))
        .route_service("/users", ServeFile::new("public/users.html"))
        .route_service("/roles", ServeFile::new("public/roles.html"))
        .route_service("/login", ServeFile::new("public/login.html"))
        .route_service("/dashboard", ServeFile::new("public/dashboard.html"))
        // Auth & Users
        .route("/api/v1/auth/login", post(login))
        .route("/api/v1/users", get(list_users))
        .route("/api/v1/users/bulk-manager", post(bulk_assign_manager))
        .route("/api/v1/users/{id}/roles", put(sync_user_roles))
        // Roles & Permissions
        .route("/api/v1/permissions", get(list_permissions))
        .route("/api/v1/roles", get(list_roles).post(create_role))
        .route("/api/v1/roles/{id}", put(update_role).delete(delete_role))
        // Projects & Tasks
        .route("/api/v1/projects", get(list_projects).post(create_project))
        .route(
            "/api/v1/projects/{id}",
            put(update_project).delete(delete_project),
        )
        .route("/api/v1/tasks", get(list_tasks).post(create_task))
        .route("/api/v1/tasks/{id}", put(update_task).delete(delete_task))
        .route("/api/v1/tasks/{id}/evidence", post(submit_task_evidence))
        .route("/api/v1/tasks/{id}/review", post(review_task_proof))
        // Direct Manager Notifications
        .route("/api/v1/notifications", get(list_notifications))
        .route(
            "/api/v1/notifications/{id}/read",
            patch(mark_notification_read),
        )
        .fallback_service(ServeDir::new("public").append_index_html_on_directories(true))
        .with_state(pool);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(|e| DbError::Config(format!("Bind failed: {e}")))?;

    println!("EliteWorkTracker running at http://{}", addr);
    axum::serve(listener, app)
        .await
        .map_err(|e| DbError::Config(format!("Server error: {e}")))?;

    Ok(())
}