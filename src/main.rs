use anyhow::Result;
use sea_orm::{ConnectOptions, Database};

use crate::app::AppState;
use crate::config::Config;

pub mod app;
pub mod config;
pub mod error;
pub mod result;

pub mod entity;
pub mod handler;
pub mod route;
pub mod service;
pub mod view;

#[tokio::main]
async fn main() -> Result<()> {
    // 加载项目根目录下的 .env（生产环境通常无此文件，忽略缺失）
    let _ = dotenvy::dotenv();

    // 初始化日志
    tracing_subscriber::fmt()
        .with_level(true)
        .with_max_level(tracing::Level::INFO)
        .init();

    // 读取配置
    let config = Config::from_env()?;

    let mut opt = ConnectOptions::new(config.db.url);
    opt.max_connections(config.db.max_connections)
        .min_connections(config.db.min_connections)
        .connect_timeout(config.db.connect_timeout)
        .acquire_timeout(config.db.acquire_timeout)
        .idle_timeout(config.db.idle_timeout)
        .max_lifetime(config.db.max_lifetime)
        .sqlx_logging(false);

    let db = Database::connect(opt).await?;

    // 将数据库架构与实体定义同步
    db.get_schema_registry("uqubang-admin::entity::*")
        .sync(&db)
        .await?;

    let state = AppState { db };

    // build our application with a single route
    let app = route::app(state);

    // run our app with hyper, listening globally
    let addr = format!("{}:{}", config.server.host, config.server.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("服务启动：{}", addr);
    axum::serve(listener, app).await?;

    Ok(())
}
