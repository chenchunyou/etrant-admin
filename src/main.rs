use std::time::Duration;

use anyhow::Result;
use sea_orm::{ConnectOptions, Database};

use crate::app::AppState;

pub mod app;
pub mod result;
pub mod error;

pub mod entity;
pub mod view;
pub mod route;
pub mod service;
pub mod handler;

#[tokio::main]
async fn main() -> Result<()> {
    // 初始化日志
    tracing_subscriber::fmt()
        .with_level(true)
        .with_max_level(tracing::Level::INFO)
        .init();

    let mut opt = ConnectOptions::new("mysql://root:ccy19970407@localhost/uqubang_admin");
    opt.max_connections(10)
        .min_connections(5)
        .connect_timeout(Duration::from_secs(3))
        .acquire_timeout(Duration::from_secs(3))
        .idle_timeout(Duration::from_secs(30))
        .max_lifetime(Duration::from_secs(300))
        .sqlx_logging(false);

    let db = Database::connect(opt).await?;

    // 将数据库架构与实体定义同步
    db.get_schema_registry("uqubang-admin::entity::*")
        .sync(&db)
        .await?;

    let state = AppState { db };

    // build our application with a single route
    let app = route::app(state);

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    tracing::info!("服务启动：0.0.0.0:3000");
    axum::serve(listener, app).await?;

    Ok(())
}
