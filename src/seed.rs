//! 启动时幂等 seed 基础数据：超级管理员角色、admin 用户、全量菜单权限点。
//!
//! 幂等规则：角色按 code、用户按 username 判存在；菜单仅在表为空时插入整棵树；
//! admin→super_admin 关联始终确保存在；super_admin→菜单的关联仅在本次插入了
//! 角色或菜单时建立，避免对已运行的库全量重插。

use anyhow::{Context, Result};
use sea_orm::{
    ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter,
    sea_query::value::prelude::chrono,
};

use crate::entity::{menu, role, role_menu, user, user_role};

/// 超级管理员角色编码
const SUPER_ADMIN_CODE: &str = "super_admin";
/// 初始管理员用户名
const ADMIN_USERNAME: &str = "admin";

pub async fn run(db: &DatabaseConnection) -> Result<()> {
    let (role_id, role_inserted) = ensure_super_admin_role(db).await?;
    let user_id = ensure_admin_user(db).await?;
    let menus_inserted = seed_menus(db).await?;

    // admin → super_admin 关联始终确保（幂等）
    ensure_user_role(db, user_id, role_id).await?;

    // 本次插入了角色或菜单时，把 super_admin 关联到全部菜单
    if role_inserted || menus_inserted {
        link_role_to_all_menus(db, role_id).await?;
    }
    Ok(())
}

/// 确保 super_admin 角色存在，返回 (角色 id, 是否本次插入)
async fn ensure_super_admin_role(db: &DatabaseConnection) -> Result<(u64, bool)> {
    if let Some(r) = role::Entity::find()
        .filter(role::Column::Code.eq(SUPER_ADMIN_CODE))
        .one(db)
        .await?
    {
        tracing::info!(id = r.id, "seed: 超级管理员角色已存在，跳过");
        return Ok((r.id, false));
    }
    let now = chrono::Utc::now().fixed_offset();
    let res = role::Entity::insert(role::ActiveModel {
        name: Set("超级管理员".into()),
        code: Set(SUPER_ADMIN_CODE.into()),
        description: Set(Some("拥有全部菜单与接口权限".into())),
        created_at: Set(now),
        updated_at: Set(now),
        ..Default::default()
    })
    .exec(db)
    .await
    .context("seed: 插入超级管理员角色失败")?;
    tracing::info!(
        id = res.last_insert_id,
        "seed: 创建超级管理员角色 super_admin"
    );
    Ok((res.last_insert_id, true))
}

/// 确保 admin 用户存在，返回用户 id
async fn ensure_admin_user(db: &DatabaseConnection) -> Result<u64> {
    if let Some(u) = user::Entity::find()
        .filter(user::Column::Username.eq(ADMIN_USERNAME))
        .one(db)
        .await?
    {
        tracing::info!(id = u.id, "seed: 管理员用户已存在，跳过");
        return Ok(u.id);
    }
    // bcrypt 是 CPU 密集型同步操作，放阻塞线程池，避免阻塞 tokio 运行时
    let password = tokio::task::spawn_blocking(|| bcrypt::hash("admin123", bcrypt::DEFAULT_COST))
        .await
        .context("seed: 密码哈希任务执行失败")?
        .context("seed: 密码哈希失败")?;
    let now = chrono::Utc::now().fixed_offset();
    let res = user::Entity::insert(user::ActiveModel {
        username: Set(ADMIN_USERNAME.into()),
        name: Set("系统管理员".into()),
        password: Set(password),
        created_at: Set(now),
        updated_at: Set(now),
        ..Default::default()
    })
    .exec(db)
    .await
    .context("seed: 插入管理员用户失败")?;
    tracing::info!(
        id = res.last_insert_id,
        "seed: 创建管理员用户 admin（初始密码 admin123）"
    );
    Ok(res.last_insert_id)
}

/// 菜单表为空时插入全量菜单树（含 button 权限点），返回是否插入
async fn seed_menus(db: &DatabaseConnection) -> Result<bool> {
    let count = menu::Entity::find().count(db).await?;
    if count > 0 {
        tracing::info!(count, "seed: 菜单表非空，跳过菜单 seed");
        return Ok(false);
    }

    // 系统管理（directory）
    let system = insert_menu(db, None, "系统管理", "directory", Some("/system"), None, 1).await?;

    // 用户管理
    let user_mgmt = insert_menu(
        db,
        Some(system),
        "用户管理",
        "menu",
        Some("/system/user"),
        None,
        1,
    )
    .await?;
    insert_button(db, user_mgmt, "用户查询", "GET", "/user", 1).await?;
    insert_button(db, user_mgmt, "用户新增", "POST", "/user", 2).await?;
    insert_button(db, user_mgmt, "用户详情", "GET", "/user/{id}", 3).await?;
    insert_button(db, user_mgmt, "用户编辑", "PUT", "/user/{id}", 4).await?;
    insert_button(db, user_mgmt, "用户删除", "DELETE", "/user/{id}", 5).await?;
    insert_button(
        db,
        user_mgmt,
        "用户批量删除",
        "POST",
        "/user/batch-delete",
        6,
    )
    .await?;

    // 角色管理
    let role_mgmt = insert_menu(
        db,
        Some(system),
        "角色管理",
        "menu",
        Some("/system/role"),
        None,
        2,
    )
    .await?;
    insert_button(db, role_mgmt, "角色查询", "GET", "/role", 1).await?;
    insert_button(db, role_mgmt, "角色新增", "POST", "/role", 2).await?;
    insert_button(db, role_mgmt, "角色详情", "GET", "/role/{id}", 3).await?;
    insert_button(db, role_mgmt, "角色编辑", "PUT", "/role/{id}", 4).await?;
    insert_button(db, role_mgmt, "角色删除", "DELETE", "/role/{id}", 5).await?;
    insert_button(
        db,
        role_mgmt,
        "角色批量删除",
        "POST",
        "/role/batch-delete",
        6,
    )
    .await?;
    insert_button(db, role_mgmt, "角色分配菜单", "PUT", "/role/{id}/menus", 7).await?;

    // 菜单管理
    let menu_mgmt = insert_menu(
        db,
        Some(system),
        "菜单管理",
        "menu",
        Some("/system/menu"),
        None,
        3,
    )
    .await?;
    insert_button(db, menu_mgmt, "菜单查询", "GET", "/menu", 1).await?;
    insert_button(db, menu_mgmt, "菜单树查询", "GET", "/menu/tree", 2).await?;
    insert_button(db, menu_mgmt, "菜单新增", "POST", "/menu", 3).await?;
    insert_button(db, menu_mgmt, "菜单详情", "GET", "/menu/{id}", 4).await?;
    insert_button(db, menu_mgmt, "菜单编辑", "PUT", "/menu/{id}", 5).await?;
    insert_button(db, menu_mgmt, "菜单删除", "DELETE", "/menu/{id}", 6).await?;

    tracing::info!("seed: 插入全量菜单树（系统管理 / 用户、角色、菜单管理及权限点）");
    Ok(true)
}

/// 确保 admin → super_admin 关联存在
async fn ensure_user_role(db: &DatabaseConnection, user_id: u64, role_id: u64) -> Result<()> {
    let exists = user_role::Entity::find()
        .filter(user_role::Column::UserId.eq(user_id))
        .filter(user_role::Column::RoleId.eq(role_id))
        .one(db)
        .await?
        .is_some();
    if exists {
        return Ok(());
    }
    user_role::Entity::insert(user_role::ActiveModel {
        user_id: Set(user_id),
        role_id: Set(role_id),
    })
    .exec(db)
    .await
    .context("seed: 插入 admin 角色关联失败")?;
    Ok(())
}

/// 把角色关联到当前全部菜单
async fn link_role_to_all_menus(db: &DatabaseConnection, role_id: u64) -> Result<()> {
    let menu_ids: Vec<u64> = menu::Entity::find()
        .all(db)
        .await?
        .into_iter()
        .map(|m| m.id)
        .collect();
    if menu_ids.is_empty() {
        return Ok(());
    }
    let rows = menu_ids.into_iter().map(|menu_id| role_menu::ActiveModel {
        role_id: Set(role_id),
        menu_id: Set(menu_id),
    });
    role_menu::Entity::insert_many(rows)
        .exec(db)
        .await
        .context("seed: 插入角色菜单关联失败")?;
    Ok(())
}

/// 插入单个菜单节点，返回自增 id
async fn insert_menu(
    db: &DatabaseConnection,
    parent_id: Option<u64>,
    name: &str,
    menu_type: &str,
    path: Option<&str>,
    method: Option<&str>,
    sort_order: i32,
) -> Result<u64> {
    let now = chrono::Utc::now().fixed_offset();
    let res = menu::Entity::insert(menu::ActiveModel {
        parent_id: Set(parent_id),
        name: Set(name.into()),
        menu_type: Set(menu_type.into()),
        path: Set(path.map(Into::into)),
        method: Set(method.map(Into::into)),
        icon: Set(None),
        sort_order: Set(sort_order),
        // button 不进侧边栏
        visible: Set(menu_type != "button"),
        status: Set(true),
        created_at: Set(now),
        updated_at: Set(now),
        ..Default::default()
    })
    .exec(db)
    .await
    .with_context(|| format!("seed: 插入菜单 {name} 失败"))?;
    Ok(res.last_insert_id)
}

/// 插入 button 型权限点（path 与 axum MatchedPath 一致）
async fn insert_button(
    db: &DatabaseConnection,
    parent_id: u64,
    name: &str,
    method: &str,
    path: &str,
    sort_order: i32,
) -> Result<()> {
    insert_menu(
        db,
        Some(parent_id),
        name,
        "button",
        Some(path),
        Some(method),
        sort_order,
    )
    .await?;
    Ok(())
}
