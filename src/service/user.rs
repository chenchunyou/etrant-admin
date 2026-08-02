use anyhow::Context;
use sea_orm::{
    ActiveValue::Set,
    ColumnTrait, DatabaseConnection, EntityLoaderTrait, EntityTrait, IntoActiveModel,
    PaginatorTrait, QueryFilter, QuerySelect, SqlErr, TransactionError, TransactionTrait,
    sea_query::value::prelude::{chrono, rust_decimal::prelude::Zero},
};

use crate::{
    entity::{user, user_role},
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
    // Entity Loader：一次查询加载用户及其角色，1-N 走 loader 批量查询，避免 N+1
    let model = user::Entity::load()
        .filter_by_id(id)
        .with(crate::entity::role::Entity)
        .one(db)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(model.into())
}

///
/// 更新（同时覆盖式设置角色）
///
pub async fn update(db: &DatabaseConnection, id: u64, param: UserUpdateParam) -> AppResult<()> {
    // 用 loader 取 ModelEx，才能转换出带关系字段的 ActiveModelEx；同时校验用户存在
    let user = user::Entity::load()
        .filter_by_id(id)
        .with(crate::entity::role::Entity)
        .one(db)
        .await?
        .ok_or(AppError::NotFound)?;

    let mut user = user.into_active_model();
    user.name = Set(param.name);
    user.updated_at = Set(chrono::Utc::now().fixed_offset());

    // role_ids 覆盖式替换原有角色：空列表表示清空
    let roles = if param.role_ids.is_empty() {
        Vec::new()
    } else {
        let ids_len = param.role_ids.len();
        let roles = crate::entity::role::Entity::find()
            .filter(crate::entity::role::Column::Id.is_in(param.role_ids))
            .all(db)
            .await?;
        if roles.len() != ids_len {
            return Err(AppError::BadRequest("部分角色不存在".into()));
        }
        roles
    };
    // Replace 语义：删除不在新集合中的旧关联、插入新关联，一次 save 完成
    user.roles
        .replace_all(roles.into_iter().map(|r| r.into_active_model().into()));

    user.save(db).await?;
    Ok(())
}

///
/// 删除
///
pub async fn delete(db: &DatabaseConnection, id: u64) -> AppResult<()> {
    // 事务：先清理 user_role 关联，再删除用户本身，避免留下指向已删除用户的孤儿关联
    db.transaction::<_, (), AppError>(|txn| {
        Box::pin(async move {
            user_role::Entity::delete_many()
                .filter(user_role::Column::UserId.eq(id))
                .exec(txn)
                .await?;
            // 通过 rows_affected 判断记录是否存在，避免多一次查询
            let res = user::Entity::delete_by_id(id).exec(txn).await?;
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
pub async fn batch_delete(db: &DatabaseConnection, param: UserBatchDeleteParam) -> AppResult<u64> {
    if param.ids.is_empty() {
        return Err(AppError::BadRequest("ids 不能为空".into()));
    }
    // 事务：先批量清理 user_role 关联，再删除用户，保证关联与主体同生共死
    db.transaction::<_, u64, AppError>(|txn| {
        Box::pin(async move {
            user_role::Entity::delete_many()
                .filter(user_role::Column::UserId.is_in(param.ids.clone()))
                .exec(txn)
                .await?;
            // 一次 DELETE ... WHERE id IN (...)，不存在的 id 自动忽略，返回实际删除条数
            let res = user::Entity::delete_many()
                .filter(user::Column::Id.is_in(param.ids))
                .exec(txn)
                .await?;
            Ok(res.rows_affected)
        })
    })
    .await
    .map_err(map_txn_err)
}

/// 将事务错误映射回 AppError：连接级错误按数据库错误处理，事务内业务错误原样返回
fn map_txn_err(e: TransactionError<AppError>) -> AppError {
    match e {
        TransactionError::Connection(db_err) => db_err.into(),
        TransactionError::Transaction(app_err) => app_err,
    }
}
