use sea_orm::DatabaseConnection;

use crate::config::AuthConfig;

/// 全局共享状态，通过 axum State 注入到各 handler
#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
    pub auth: AuthConfig,
}
