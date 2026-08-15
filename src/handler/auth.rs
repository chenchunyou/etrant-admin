use crate::{
    app::AppState,
    error::AppResult,
    result::{ApiErrorResponse, ApiResponse},
    view::auth::{LoginParam, LoginResult, RefreshParam, RefreshResult},
};
use axum::{Json, extract::State};

///
/// 登录
///
#[utoipa::path(
    post,
    path = "/auth/login",
    request_body = LoginParam,
    responses(
        (status = 200, body = ApiResponse<LoginResult>, description = "登录成功，返回 access/refresh token、access 有效期与登录用户信息"),
        (status = 401, body = ApiErrorResponse, description = "用户名或密码错误"),
    ),
    tag = "auth"
)]
pub async fn login(
    State(state): State<AppState>,
    Json(param): Json<LoginParam>,
) -> AppResult<Json<ApiResponse<LoginResult>>> {
    let result =
        crate::service::auth::login(&state.db, &state.jwt, state.auth.access_expire_secs, param)
            .await?;
    Ok(Json(ApiResponse::ok(result)))
}

///
/// 刷新 token
///
#[utoipa::path(
    post,
    path = "/auth/refresh",
    request_body = RefreshParam,
    responses(
        (status = 200, body = ApiResponse<RefreshResult>, description = "刷新成功，返回新的 access token 与滚动续期的 refresh token，并附带 access 有效期"),
        (status = 401, body = ApiErrorResponse, description = "refresh token 无效或用户不存在"),
    ),
    tag = "auth"
)]
pub async fn refresh(
    State(state): State<AppState>,
    Json(param): Json<RefreshParam>,
) -> AppResult<Json<ApiResponse<RefreshResult>>> {
    let result =
        crate::service::auth::refresh(&state.db, &state.jwt, state.auth.access_expire_secs, param)
            .await?;
    Ok(Json(ApiResponse::ok(result)))
}
