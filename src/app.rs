use sea_orm::DatabaseConnection;

use crate::config::AuthConfig;
use crate::market::{KlineHub, MarketHub};

/// 全局共享状态，通过 axum State 注入到各 handler
#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
    /// JWT 签发/校验服务（授权由 authz 直查业务表完成）
    pub jwt: crate::auth::JwtService,
    pub auth: AuthConfig,
    /// 合约标记价格广播
    pub market: MarketHub,
    /// 成交价 K 线
    pub kline: KlineHub,
}
