use std::time::Duration;

use anyhow::Result;
use sea_orm::{ConnectOptions, Database};
use tokio::signal;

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

    let app = route::app(state);

    let addr = format!("{}:{}", config.server.host, config.server.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("服务启动：{}", addr);

    // 优雅关机：收到 SIGINT(Ctrl+C)/SIGTERM 后停止接收新连接，等待在途请求处理完成
    let shutdown = async {
        let ctrl_c = async {
            signal::ctrl_c()
                .await
                .expect("install Ctrl+C handler 失败");
        };

        #[cfg(unix)]
        let terminate = async {
            signal::unix::signal(signal::unix::SignalKind::terminate())
                .expect("install SIGTERM handler 失败")
                .recv()
                .await;
        };

        #[cfg(not(unix))]
        let terminate = std::future::pending::<()>();

        tokio::select! {
            _ = ctrl_c => tracing::info!("收到中断信号，开始优雅关机"),
            _ = terminate => tracing::info!("收到终止信号，开始优雅关机"),
        }
    };

    // 关机超时上限，避免个别请求卡住导致进程无法退出
    const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(30);

    match tokio::time::timeout(
        SHUTDOWN_TIMEOUT,
        axum::serve(listener, app).with_graceful_shutdown(shutdown),
    )
    .await
    {
        Ok(result) => result?,
        Err(_) => tracing::warn!("关机超时（{}s），强制退出", SHUTDOWN_TIMEOUT.as_secs()),
    }

    tracing::info!("服务已停止");
    Ok(())
}
