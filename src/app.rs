use sea_orm::DatabaseConnection;

/// 全局共享状态，通过 axum State 注入到各 handler
#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
}
