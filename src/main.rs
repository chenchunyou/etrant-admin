use anyhow::Ok;
use sea_orm::{Database, DatabaseConnection};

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
async fn main() -> anyhow::Result<()> {
    let db: DatabaseConnection = Database::connect("mysql://root:ccy19970407@localhost/uqubang_admin").await?;
    // 将数据库架构与实体定义同步
    db.get_schema_registry("uqubang-admin::entity::*").sync(&db).await?;

    let state = AppState {
        db,
    };

    // build our application with a single route
    let app = route::app(state);

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    axum::serve(listener, app).await?;

    Ok(())
}
