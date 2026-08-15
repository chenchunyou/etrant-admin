//! 基于业务表直查的权限校验（无 casbin）。
//!
//! 权限关系唯一存于 user_role / role_menu / menu 三张表：
//! 用户 → 角色 → 菜单（button 型节点）的 (path, method) 即权限点，
//! 与请求的（路由模板, HTTP 方法）比对，改库即时生效，无需任何同步。
//! fail-closed：查询失败直接报错，不空放。

/// 无需权限点、登录即可访问的路由 (模板, 方法)
pub const BASELINE_ROUTES: &[(&str, &str)] = &[("/menu/me", "GET")];

/// 校验用户是否可访问 (path, method)。
///
/// 复用 [`crate::service::menu::user_menus`] 的三步查询（user_role → role_menu → menu），
/// status 启用且 (path, method) 与请求一致即放行。
pub async fn authorize(
    db: &sea_orm::DatabaseConnection,
    user_id: u64,
    path: &str,
    method: &str,
) -> crate::error::AppResult<bool> {
    if BASELINE_ROUTES.contains(&(path, method)) {
        return Ok(true);
    }
    let allowed = crate::service::menu::user_menus(db, user_id)
        .await?
        .into_iter()
        .any(|m| m.path.as_deref() == Some(path) && m.method.as_deref() == Some(method));
    Ok(allowed)
}
