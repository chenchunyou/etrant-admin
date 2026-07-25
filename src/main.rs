use anyhow::Ok;
use sea_orm::{Database, DatabaseConnection};

pub mod entity;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let db: DatabaseConnection = Database::connect("mysql://root:ccy19970407@localhost/uqubang_admin").await?;
    // 将数据库架构与实体定义同步
    db.get_schema_registry("uqubang-admin::entity::*").sync(&db).await?;
    Ok(())
}
