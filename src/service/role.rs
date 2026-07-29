use sea_orm::{
    ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait,
    QueryFilter, QueryOrder, QuerySelect, SqlErr,
    sea_query::{Expr, value::prelude::{chrono, rust_decimal::prelude::Zero}},
};

use crate::{
    entity::role,
    error::{AppError, AppResult},
    view::role::{RoleBatchDeleteParam, RoleUpdateParam},
};

///
/// 列表
///
pub async fn list(
    db: &DatabaseConnection,
    query: &crate::view::common::PageQuery,
) -> AppResult<crate::view::common::PageResult<crate::view::role::RoleListItem>> {
    // 按 id 降序（新角色在前），保证分页结果顺序稳定
    let list = role::Entity::find()
        .order_by(role::Column::Id, sea_orm::Order::Desc)
        .offset(query.offset())
        .limit(query.limit())
        .all(db)
        .await?
        .into_iter()
        .map(crate::view::role::RoleListItem::from)
        .collect();
    let total = role::Entity::find().count(db).await?;
    Ok(crate::view::common::PageResult::new(list, total, query))
}

///
/// 创建
///
pub async fn create(
    db: &DatabaseConnection,
    param: crate::view::role::RoleCreateParam,
) -> AppResult<()> {
    // 检查角色编码是否已存在
    if !role::Entity::find_by_code(&param.code)
        .count(db)
        .await?
        .is_zero()
    {
        return Err(AppError::Conflict("角色编码已存在".into()));
    }

    // 使用 UTC 时间，避免依赖服务器本地时区导致时间记录不一致
    let now = chrono::Utc::now().fixed_offset();
    // 写入数据库；并发导致唯一约束冲突时，同样视为"角色编码已存在"
    match role::Entity::insert(role::ActiveModel {
        name: Set(param.name),
        code: Set(param.code),
        description: Set(param.description),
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
                Err(AppError::Conflict("角色编码已存在".into()))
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
) -> AppResult<crate::view::role::RoleDetail> {
    let model = crate::entity::role::Entity::find_by_id(id)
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
    param: RoleUpdateParam,
) -> AppResult<()> {
    // 单条 UPDATE，通过 rows_affected 判断记录是否存在，避免先 SELECT 再 UPDATE
    let res = role::Entity::update_many()
        .col_expr(role::Column::Name, Expr::value(param.name))
        .col_expr(role::Column::Description, Expr::value(param.description))
        .col_expr(
            role::Column::UpdatedAt,
            Expr::value(chrono::Utc::now().fixed_offset()),
        )
        .filter(role::Column::Id.eq(id))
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
    let res = role::Entity::delete_by_id(id).exec(db).await?;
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
    param: RoleBatchDeleteParam,
) -> AppResult<u64> {
    if param.ids.is_empty() {
        return Err(AppError::BadRequest("ids 不能为空".into()));
    }
    // 一次 DELETE ... WHERE id IN (...)，不存在的 id 自动忽略，返回实际删除条数
    let res = role::Entity::delete_many()
        .filter(role::Column::Id.is_in(param.ids))
        .exec(db)
        .await?;
    Ok(res.rows_affected)
}
