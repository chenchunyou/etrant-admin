use anyhow::Context;
use sea_orm::{
    ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter,
    QuerySelect, SqlErr, sea_query::value::prelude::chrono,
};

use crate::{
    entity::user,
    error::{AppError, AppResult},
};

///
/// 列表
///
pub async fn list(
    db: &DatabaseConnection,
    query: &crate::view::common::PageQuery,
) -> AppResult<crate::view::common::PageResult<crate::view::user::UserListItem>> {
    let list = user::Entity::find()
        .offset(query.offset())
        .limit(query.limit())
        .all(db)
        .await?
        .into_iter()
        .map(crate::view::user::UserListItem::from)
        .collect();
    let total = user::Entity::find().count(db).await?;
    Ok(crate::view::common::PageResult::new(list, total, query))
}

///
/// 创建
///
pub async fn create(
    db: &DatabaseConnection,
    param: crate::view::user::UserCreateParam,
) -> AppResult<()> {
    // 检查用户名是否已存在
    if user::Entity::find()
        .filter(user::Column::Username.eq(&param.username))
        .one(db)
        .await?
        .is_some()
    {
        return Err(AppError::BadRequest("用户名已存在".into()));
    }

    let now = chrono::Local::now().fixed_offset();
    let password = bcrypt::hash(param.password, bcrypt::DEFAULT_COST).context("密码哈希失败")?;
    // 写入数据库；并发导致唯一约束冲突时，同样视为"用户名已存在"
    match user::Entity::insert(user::ActiveModel {
        username: Set(param.username),
        name: Set(param.name),
        password: Set(password),
        created_at: Set(now),
        updated_at: Set(now),
        ..Default::default()
    })
    .exec(db)
    .await
    {
        Ok(_) => Ok(()),
        Err(e) => match e.sql_err() {
            Some(SqlErr::UniqueConstraintViolation(_)) => {
                Err(AppError::BadRequest("用户名已存在".into()))
            }
            _ => Err(e.into()),
        },
    }
}
