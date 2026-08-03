use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};

use crate::app::AppState;
use crate::auth::{AuthUser, TOKEN_TYPE_ACCESS, decode_token};
use crate::error::AppError;

/// JWT 鉴权中间件：校验 Authorization: Bearer <access_token>，
/// 通过后将 AuthUser 与 Permissions 注入 request extension，供 handler 与 require layer 使用。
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
    // 加载当前用户权限码（fail-closed：查库失败直接报错，不空放）
    let perms = crate::service::menu::load_user_permissions(&state.db, claims.sub).await?;
    // 注入当前用户与权限，供下游 AuthUser 提取器与 require layer 使用
    request.extensions_mut().insert(AuthUser(claims.sub));
    request.extensions_mut().insert(perms);

    Ok(next.run(request).await)
}

/// 声明式权限校验 layer：在路由上 `.layer(require!("menu:list"))` 即要求当前用户持有该权限码。
/// 从 request extension 取 auth_middleware 注入的 Permissions，未持有则 403；未登录则 401。
///
/// 用宏而非函数：`from_fn` 返回的 `FromFnLayer`（闭包类型不可名）必须在此处展开，
/// 才能满足 `MethodRouter::layer` 对其 `Service` 的 trait bound。
macro_rules! require {
    ($code:literal) => {
        axum::middleware::from_fn::<_, (axum::extract::Request,)>(
            move |request: axum::extract::Request, next: axum::middleware::Next| async move {
                let Some(perms) = request
                    .extensions()
                    .get::<$crate::auth::Permissions>()
                    .cloned()
                else {
                    return axum::response::IntoResponse::into_response(
                        $crate::error::AppError::Unauthorized,
                    );
                };
                if !perms.contains($code) {
                    return axum::response::IntoResponse::into_response(
                        $crate::error::AppError::Forbidden(format!("缺少权限: {}", $code)),
                    );
                }
                next.run(request).await
            },
        )
    };
}
pub(crate) use require;
