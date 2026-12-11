use anyhow::Result;
use sea_orm::{ConnectOptions, Database};

use crate::app::AppState;
use crate::config::Config;

pub mod app;
pub mod auth;
pub mod authz;
pub mod config;
pub mod error;
pub mod openapi;
pub mod result;

pub mod entity;
pub mod handler;
pub mod market;
pub mod route;
pub mod seed;
pub mod service;
pub mod view;

#[tokio::main]
async fn main() -> Result<()> {
    // 加载项目根目录下的 .env（生产环境通常无此文件，忽略缺失）
    let _ = dotenvy::dotenv();

    // 读取配置（日志初始化依赖其中的级别）
    let config: Config = Config::from_env()?;

    // 初始化日志
    tracing_subscriber::fmt()
        .with_level(true)
        .with_max_level(config.log.level)
        .init();

    let mut opt = ConnectOptions::new(config.db.url);
    opt.max_connections(config.db.max_connections)
        .min_connections(config.db.min_connections)
        .connect_timeout(config.db.connect_timeout)
        .acquire_timeout(config.db.acquire_timeout)
        .idle_timeout(config.db.idle_timeout)
        .max_lifetime(config.db.max_lifetime)
        .sqlx_logging(config.log.sqlx_logging)
        .sqlx_logging_level(config.log.sqlx_logging_level);

    let db = Database::connect(opt).await?;

    // 将数据库架构与实体定义同步
    db.get_schema_registry("etrant-admin::entity::*")
        .sync(&db)
        .await?;

    // 幂等 seed 基础数据（超级管理员角色、admin 用户、全量菜单权限点）
    crate::seed::run(&db).await?;

    // JWT 服务（授权由 authz 直查业务表完成，无需额外状态）
    let jwt = crate::auth::JwtService::new(&config.auth.jwt_config());

    let market = crate::market::MarketHub::new();
    market.spawn_feed(config.market.proxy_url.clone());
    let kline = crate::market::KlineHub::start(config.market.proxy_url.clone())?;

    let state = AppState {
        db,
        jwt,
        auth: config.auth.clone(),
        market,
        kline,
    };

    let app = route::app(state);

    let addr = format!("{}:{}", config.server.host, config.server.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("服务启动：{}", addr);

    axum::serve(listener, app).await?;
    Ok(())
}
