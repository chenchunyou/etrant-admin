use axum::{
    extract::{MatchedPath, Request, State},
    http::header::AUTHORIZATION,
    middleware::Next,
    response::Response,
};

use crate::app::AppState;
use crate::error::AppError;

/// 认证 + 鉴权中间件：
/// 1. 校验 `Authorization: Bearer <access_token>`（JWT 由 [`crate::auth::JwtService`] 处理）；
/// 2. 以（路由模板, HTTP 方法）为权限点直查业务表校验（见 [`crate::authz`]）；
/// 3. 通过后注入 [`crate::auth::AuthUser`] 供 handler 提取。
///
/// 路由模板优先取 `MatchedPath`（如 `/user/{id}`），使路径参数接口只需一条权限记录；
/// 取不到时退回原始请求路径。
pub async fn auth_guard(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Result<Response, AppError> {
    // 认证：解析并校验 access token
    let token = request
        .headers()
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(str::trim)
        .ok_or(AppError::Unauthorized)?;
    let claims = state.jwt.decode(token)?;
    let user_id: u64 = claims.sub.parse().map_err(|_| AppError::Unauthorized)?;

    // 鉴权：(路由模板, HTTP 方法) 必须是用户的权限点或基线路由
    let path = request
        .extensions()
        .get::<MatchedPath>()
        .map(|p| p.as_str().to_string())
        .unwrap_or_else(|| request.uri().path().to_string());
    let method = request.method().as_str();
    if !crate::authz::authorize(&state.db, user_id, &path, method).await? {
        return Err(AppError::Forbidden("禁止访问".into()));
    }

    request
        .extensions_mut()
        .insert(crate::auth::AuthUser { id: user_id });
    Ok(next.run(request).await)
}
