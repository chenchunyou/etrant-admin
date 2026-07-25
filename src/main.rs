use anyhow::Ok;
use axum::{Router, routing::get};
use sea_orm::{Database, DatabaseConnection};

pub mod entity;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let db: DatabaseConnection = Database::connect("mysql://root:ccy19970407@localhost/uqubang_admin").await?;
    // 将数据库架构与实体定义同步
    db.get_schema_registry("uqubang-admin::entity::*").sync(&db).await?;


    // build our application with a single route
    let app = Router::new().route("/", get(|| async { "Hello, World!" }));

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    axum::serve(listener, app).await?;

    Ok(())
}
