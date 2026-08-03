use sea_orm::{
    ActiveValue::Set,
    ColumnTrait, DatabaseConnection, EntityLoaderTrait, EntityTrait, IntoActiveModel,
    PaginatorTrait, QueryFilter, QuerySelect, SqlErr, TransactionError, TransactionTrait,
    sea_query::{
        Expr,
        value::prelude::{chrono, rust_decimal::prelude::Zero},
    },
};

use crate::{
    entity::{menu, role, role_menu, user_role},
    error::{AppError, AppResult},
    view::role::{RoleBatchDeleteParam, RoleMenusParam, RoleUpdateParam},
};

///
/// 列表
///
pub async fn list(
    db: &DatabaseConnection,
    query: &crate::view::common::PageQuery,
) -> AppResult<crate::view::common::PageResult<crate::view::role::RoleListItem>> {
    let list = role::Entity::find()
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
    // 用 loader 取 ModelEx，才能在 RoleDetail 中带上 menu_ids；同时校验角色存在
    let model = role::Entity::load()
        .filter_by_id(id)
        .with(menu::Entity)
        .one(db)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(model.into())
}

///
/// 更新
///
pub async fn update(db: &DatabaseConnection, id: u64, param: RoleUpdateParam) -> AppResult<()> {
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
    // 事务：先清理 user_role 关联，再删除角色本身，避免留下指向已删除角色的孤儿关联
    db.transaction::<_, (), AppError>(|txn| {
        Box::pin(async move {
            user_role::Entity::delete_many()
                .filter(user_role::Column::RoleId.eq(id))
                .exec(txn)
                .await?;
            role_menu::Entity::delete_many()
                .filter(role_menu::Column::RoleId.eq(id))
                .exec(txn)
                .await?;
            // 通过 rows_affected 判断记录是否存在，避免多一次查询
            let res = role::Entity::delete_by_id(id).exec(txn).await?;
            if res.rows_affected == 0 {
                return Err(AppError::NotFound);
            }
            Ok(())
        })
    })
    .await
    .map_err(map_txn_err)
}

///
/// 批量删除
///
pub async fn batch_delete(db: &DatabaseConnection, param: RoleBatchDeleteParam) -> AppResult<u64> {
    if param.ids.is_empty() {
        return Err(AppError::BadRequest("ids 不能为空".into()));
    }
    // 事务：先批量清理 user_role 关联，再删除角色，保证关联与主体同生共死
    db.transaction::<_, u64, AppError>(|txn| {
        Box::pin(async move {
            user_role::Entity::delete_many()
                .filter(user_role::Column::RoleId.is_in(param.ids.clone()))
                .exec(txn)
                .await?;
            role_menu::Entity::delete_many()
                .filter(role_menu::Column::RoleId.is_in(param.ids.clone()))
                .exec(txn)
                .await?;
            // 一次 DELETE ... WHERE id IN (...)，不存在的 id 自动忽略，返回实际删除条数
            let res = role::Entity::delete_many()
                .filter(role::Column::Id.is_in(param.ids))
                .exec(txn)
                .await?;
            Ok(res.rows_affected)
        })
    })
    .await
    .map_err(map_txn_err)
}

///
/// 给角色覆盖式分配菜单（空列表表示清空）
///
pub async fn assign_menus(
    db: &DatabaseConnection,
    role_id: u64,
    param: RoleMenusParam,
) -> AppResult<()> {
    // loader 取 ModelEx，才能 replace_all 关联；同时校验角色存在
    let role = role::Entity::load()
        .filter_by_id(role_id)
        .with(menu::Entity)
        .one(db)
        .await?
        .ok_or(AppError::NotFound)?;

    // 校验 menu_ids 全部存在（空列表 = 清空）
    let menus = if param.menu_ids.is_empty() {
        Vec::new()
    } else {
        let ids_len = param.menu_ids.len();
        let found = menu::Entity::find()
            .filter(menu::Column::Id.is_in(param.menu_ids))
            .all(db)
            .await?;
        if found.len() != ids_len {
            return Err(AppError::BadRequest("部分菜单不存在".into()));
        }
        found
    };

    let mut role = role.into_active_model();
    role.updated_at = Set(chrono::Utc::now().fixed_offset());
    // Replace 语义：删除不在新集合中的旧关联、插入新关联，一次 save 完成
    role.menus
        .replace_all(menus.into_iter().map(|m| m.into_active_model().into()));
    role.save(db).await?;
    Ok(())
}

/// 将事务错误映射回 AppError：连接级错误按数据库错误处理，事务内业务错误原样返回
fn map_txn_err(e: TransactionError<AppError>) -> AppError {
    match e {
        TransactionError::Connection(db_err) => db_err.into(),
        TransactionError::Transaction(app_err) => app_err,
    }
}
