use std::collections::HashSet;

use sea_orm::{
    ActiveValue::Set,
    ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
    QuerySelect, TransactionError, TransactionTrait,
    sea_query::{Expr, value::prelude::chrono},
};

use crate::{
    auth::Permissions,
    entity::{menu, role_menu, user_role},
    error::{AppError, AppResult},
    view::{
        common::{PageQuery, PageResult},
        menu::{
            MenuCreateParam, MenuDetail, MenuListItem, MenuTreeNode, MenuType, MenuUpdateParam,
            UserMenuResult,
        },
    },
};

/// 登录用户拥有的、status 启用的菜单（去重）。中间件聚合权限与 /menu/me 共用
pub async fn user_menus(db: &DatabaseConnection, user_id: u64) -> AppResult<Vec<menu::Model>> {
    // 1) 用户的角色 id
    let role_ids: Vec<u64> = user_role::Entity::find()
        .filter(user_role::Column::UserId.eq(user_id))
        .all(db)
        .await?
        .into_iter()
        .map(|r| r.role_id)
        .collect();
    if role_ids.is_empty() {
        return Ok(Vec::new());
    }
    // 2) 这些角色关联的 menu_id（去重交给第 3 步按主键查）
    let menu_ids: Vec<u64> = role_menu::Entity::find()
        .filter(role_menu::Column::RoleId.is_in(role_ids))
        .all(db)
        .await?
        .into_iter()
        .map(|rm| rm.menu_id)
        .collect();
    if menu_ids.is_empty() {
        return Ok(Vec::new());
    }
    // 3) status 启用的菜单（按主键查天然去重）
    let menus = menu::Entity::find()
        .filter(menu::Column::Id.is_in(menu_ids))
        .filter(menu::Column::Status.eq(true))
        .order_by_asc(menu::Column::SortOrder)
        .all(db)
        .await?;
    Ok(menus)
}

/// 登录用户的权限码集合（鉴权中间件用）
pub async fn load_user_permissions(
    db: &DatabaseConnection,
    user_id: u64,
) -> AppResult<Permissions> {
    let codes = user_menus(db, user_id)
        .await?
        .into_iter()
        .filter_map(|m| m.code)
        .collect::<HashSet<_>>();
    Ok(Permissions(codes))
}

///
/// 列表
///
pub async fn list(
    db: &DatabaseConnection,
    query: &PageQuery,
) -> AppResult<PageResult<MenuListItem>> {
    let list = menu::Entity::find()
        .order_by_asc(menu::Column::SortOrder)
        .offset(query.offset())
        .limit(query.limit())
        .all(db)
        .await?
        .into_iter()
        .map(MenuListItem::from)
        .collect();
    let total = menu::Entity::find().count(db).await?;
    Ok(PageResult::new(list, total, query))
}

///
/// 全量菜单树（管理后台配置用）
///
pub async fn tree(db: &DatabaseConnection) -> AppResult<Vec<MenuTreeNode>> {
    let nodes: Vec<MenuTreeNode> = menu::Entity::find()
        .order_by_asc(menu::Column::SortOrder)
        .all(db)
        .await?
        .iter()
        .map(MenuTreeNode::from)
        .collect();
    Ok(build_tree(nodes))
}

///
/// 当前登录用户的菜单与权限（/menu/me）
///
pub async fn current_user(db: &DatabaseConnection, user_id: u64) -> AppResult<UserMenuResult> {
    let menus = user_menus(db, user_id).await?;
    // 可见菜单树：排除 Button（按钮不进侧边栏）
    let nodes: Vec<MenuTreeNode> = menus
        .iter()
        .filter(|m| {
            let mt: MenuType = m.menu_type.as_str().into();
            !mt.is_button()
        })
        .map(MenuTreeNode::from)
        .collect();
    let tree = build_tree(nodes);
    // 权限码：所有带 code 的节点（Button 必有，Directory/Menu 可选）
    let permissions = menus
        .into_iter()
        .filter_map(|m| m.code)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    Ok(UserMenuResult {
        menus: tree,
        permissions,
    })
}

///
/// 创建
///
pub async fn create(db: &DatabaseConnection, param: MenuCreateParam) -> AppResult<()> {
    // 校验父菜单存在（非根时）
    if let Some(pid) = param.parent_id
        && menu::Entity::find_by_id(pid).one(db).await?.is_none()
    {
        return Err(AppError::BadRequest("父菜单不存在".into()));
    }
    let now = chrono::Utc::now().fixed_offset();
    menu::Entity::insert(menu::ActiveModel {
        parent_id: Set(param.parent_id),
        name: Set(param.name),
        menu_type: Set(param.menu_type.to_string()),
        code: Set(param.code),
        path: Set(param.path),
        icon: Set(param.icon),
        sort_order: Set(param.sort_order),
        visible: Set(param.visible),
        status: Set(param.status),
        created_at: Set(now),
        updated_at: Set(now),
        ..Default::default()
    })
    .exec(db)
    .await?;
    Ok(())
}

///
/// 详情
///
pub async fn find_by_id(db: &DatabaseConnection, id: u64) -> AppResult<MenuDetail> {
    let model = menu::Entity::find_by_id(id)
        .one(db)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(model.into())
}

///
/// 更新（含防环校验）
///
pub async fn update(db: &DatabaseConnection, id: u64, param: MenuUpdateParam) -> AppResult<()> {
    // 校验父菜单 + 防环（新父节点不能是自身或自己的后代）
    if let Some(pid) = param.parent_id {
        if pid == id {
            return Err(AppError::BadRequest("不能将菜单挂到自身下".into()));
        }
        let descendants = collect_descendants(db, id).await?;
        if descendants.contains(&pid) {
            return Err(AppError::BadRequest("不能将菜单挂到其子节点下".into()));
        }
        if menu::Entity::find_by_id(pid).one(db).await?.is_none() {
            return Err(AppError::BadRequest("父菜单不存在".into()));
        }
    }
    let res = menu::Entity::update_many()
        .col_expr(menu::Column::ParentId, Expr::value(param.parent_id))
        .col_expr(menu::Column::Name, Expr::value(param.name))
        .col_expr(
            menu::Column::MenuType,
            Expr::value(param.menu_type.to_string()),
        )
        .col_expr(menu::Column::Code, Expr::value(param.code))
        .col_expr(menu::Column::Path, Expr::value(param.path))
        .col_expr(menu::Column::Icon, Expr::value(param.icon))
        .col_expr(menu::Column::SortOrder, Expr::value(param.sort_order))
        .col_expr(menu::Column::Visible, Expr::value(param.visible))
        .col_expr(menu::Column::Status, Expr::value(param.status))
        .col_expr(
            menu::Column::UpdatedAt,
            Expr::value(chrono::Utc::now().fixed_offset()),
        )
        .filter(menu::Column::Id.eq(id))
        .exec(db)
        .await?;
    if res.rows_affected == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

///
/// 删除（有子节点拒绝；事务内清理 role_menu）
///
pub async fn delete(db: &DatabaseConnection, id: u64) -> AppResult<()> {
    // 有子节点则拒绝，避免产生孤儿
    let has_child = menu::Entity::find()
        .filter(menu::Column::ParentId.eq(id))
        .count(db)
        .await?
        > 0;
    if has_child {
        return Err(AppError::Conflict("存在子菜单，请先删除子节点".into()));
    }
    db.transaction::<_, (), AppError>(|txn| {
        Box::pin(async move {
            role_menu::Entity::delete_many()
                .filter(role_menu::Column::MenuId.eq(id))
                .exec(txn)
                .await?;
            let res = menu::Entity::delete_by_id(id).exec(txn).await?;
            if res.rows_affected == 0 {
                return Err(AppError::NotFound);
            }
            Ok(())
        })
    })
    .await
    .map_err(map_txn_err)
}

/// 收集指定菜单的所有后代 id（不含自身），用于 update 防环
async fn collect_descendants(db: &DatabaseConnection, id: u64) -> AppResult<Vec<u64>> {
    let mut descendants = Vec::new();
    let mut frontier = vec![id];
    while let Some(cur) = frontier.pop() {
        let children: Vec<u64> = menu::Entity::find()
            .filter(menu::Column::ParentId.eq(cur))
            .all(db)
            .await?
            .into_iter()
            .map(|m| m.id)
            .collect();
        for c in children {
            if !descendants.contains(&c) {
                descendants.push(c);
                frontier.push(c);
            }
        }
    }
    Ok(descendants)
}

/// 由扁平节点构建菜单树（根节点 parent_id = None）
fn build_tree(nodes: Vec<MenuTreeNode>) -> Vec<MenuTreeNode> {
    build_children(&nodes, None)
}

fn build_children(all: &[MenuTreeNode], parent_id: Option<u64>) -> Vec<MenuTreeNode> {
    let mut children: Vec<MenuTreeNode> = all
        .iter()
        .filter(|n| n.parent_id == parent_id)
        .cloned()
        .map(|mut n| {
            n.children = build_children(all, Some(n.id));
            n
        })
        .collect();
    children.sort_by_key(|n| n.sort_order);
    children
}

/// 将事务错误映射回 AppError
fn map_txn_err(e: TransactionError<AppError>) -> AppError {
    match e {
        TransactionError::Connection(db_err) => db_err.into(),
        TransactionError::Transaction(app_err) => app_err,
    }
}
