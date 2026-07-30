use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};

use crate::app::AppState;
use crate::auth::{AuthUser, decode_token, TOKEN_TYPE_ACCESS};
use crate::error::AppError;

/// JWT 鉴权中间件：校验 Authorization: Bearer <access_token>，
/// 通过后将 AuthUser 注入 request extension 供 handler 提取。
///
/// 注意：当前未挂载到任何路由（仅签发 token，暂不拦截），
/// 后续接入时在受保护路由上 `.layer(axum::middleware::from_fn_with_state(state, auth_middleware))`。
pub async fn auth_middleware(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Result<Response, AppError> {
    // 解析 Authorization 头
    let token = request
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(str::trim)
        .ok_or(AppError::Unauthorized)?;

    // 校验 access token
    let claims = decode_token(token, &state.auth.jwt_secret, TOKEN_TYPE_ACCESS)?;
    // 注入当前用户，供下游 handler 用 AuthUser 提取器获取
    request.extensions_mut().insert(AuthUser(claims.sub));

    Ok(next.run(request).await)
}
