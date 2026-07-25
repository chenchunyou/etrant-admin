use anyhow::Ok;
use sea_orm::{DatabaseConnection, EntityTrait, PaginatorTrait, QuerySelect};

use crate::entity::user;

///
/// 列表
/// 
pub async fn list(db: &DatabaseConnection, query: &crate::view::common::PageQuery) -> anyhow::Result<crate::view::common::PageResult<crate::view::user::UserListItem>> {
    let list = user::Entity::find()
            .offset(query.offset())
            .limit(query.limit())
            .all(db)
            .await?
            .into_iter()
            .map(crate::view::user::UserListItem::from)
            .collect();
    let total = user::Entity::find()
        .count(db)
        .await?;
    Ok(crate::view::common::PageResult::new(list, total, query))
}