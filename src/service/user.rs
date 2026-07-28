use anyhow::Context;
use sea_orm::{
    ActiveValue::Set, ColumnTrait,
    DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
    QuerySelect, SqlErr,
    sea_query::{Expr, value::prelude::{chrono, rust_decimal::prelude::Zero}},
};

use crate::{
    entity::user,
    error::{AppError, AppResult},
    view::user::{UserBatchDeleteParam, UserUpdateParam},
};

///
/// 列表
///
pub async fn list(
    db: &DatabaseConnection,
    query: &crate::view::common::PageQuery,
) -> AppResult<crate::view::common::PageResult<crate::view::user::UserListItem>> {
    // 按 id 降序（新用户在前），保证分页结果顺序稳定
    let list = user::Entity::find()
        .order_by(user::Column::Id, sea_orm::Order::Desc)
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
    if !user::Entity::find_by_username(&param.username)
        .count(db)
        .await?
        .is_zero()
    {
        return Err(AppError::Conflict("用户名已存在".into()));
    }

    // 使用 UTC 时间，避免依赖服务器本地时区导致时间记录不一致
    let now = chrono::Utc::now().fixed_offset();
    // bcrypt 是 CPU 密集型同步操作，放到阻塞线程池执行，避免阻塞 tokio 运行时
    let password =
        tokio::task::spawn_blocking(move || bcrypt::hash(param.password, bcrypt::DEFAULT_COST))
            .await
            .context("密码哈希任务执行失败")?
            .context("密码哈希失败")?;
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
                Err(AppError::Conflict("用户名已存在".into()))
            }
            _ => Err(e.into()),
        },
    }
}

///
/// 详情
///
pub async fn find_by_id(
    db: &DatabaseConnection,
    id: u64,
) -> AppResult<crate::view::user::UserDetail> {
    let model = crate::entity::user::Entity::find_by_id(id)
        .one(db)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(model.into())
}

///
/// 更新
///
pub async fn update(
    db: &DatabaseConnection,
    id: u64,
    param: UserUpdateParam,
) -> AppResult<()> {
    // 单条 UPDATE，通过 rows_affected 判断记录是否存在，避免先 SELECT 再 UPDATE
    let res = user::Entity::update_many()
        .col_expr(user::Column::Name, Expr::value(param.name))
        .col_expr(
            user::Column::UpdatedAt,
            Expr::value(chrono::Utc::now().fixed_offset()),
        )
        .filter(user::Column::Id.eq(id))
        .exec(db)
        .await?;
    if res.rows_affected == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

///
/// 删除
///
pub async fn delete(db: &DatabaseConnection, id: u64) -> AppResult<()> {
    // 通过 rows_affected 判断记录是否存在，避免多一次查询
    let res = user::Entity::delete_by_id(id).exec(db).await?;
    if res.rows_affected == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

///
/// 批量删除
///
pub async fn batch_delete(
    db: &DatabaseConnection,
    param: UserBatchDeleteParam,
) -> AppResult<u64> {
    if param.ids.is_empty() {
        return Err(AppError::BadRequest("ids 不能为空".into()));
    }
    // 一次 DELETE ... WHERE id IN (...)，不存在的 id 自动忽略，返回实际删除条数
    let res = user::Entity::delete_many()
        .filter(user::Column::Id.is_in(param.ids))
        .exec(db)
        .await?;
    Ok(res.rows_affected)
}
