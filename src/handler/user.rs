use crate::{
    app::AppState,
    error::AppResult,
    result::ApiResponse,
    view::{
        common::{PageQuery, PageResult},
        user::{UserBatchDeleteParam, UserCreateParam, UserDetail, UserListItem, UserUpdateParam},
    },
};
use axum::{
    Json,
    extract::{Path, Query, State},
};
use serde_json::json;

pub async fn list(
    State(state): State<AppState>,
    Query(query): Query<PageQuery>,
) -> AppResult<Json<ApiResponse>> {
    let page: PageResult<UserListItem> = crate::service::user::list(&state.db, &query).await?;
    Ok(Json(ApiResponse::ok(page)))
}

pub async fn create(
    State(state): State<AppState>,
    Json(param): Json<UserCreateParam>,
) -> AppResult<Json<ApiResponse>> {
    crate::service::user::create(&state.db, param).await?;
    Ok(Json(ApiResponse::ok_empty()))
}

///
/// 查询用户详情
///
pub async fn detail(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> AppResult<Json<ApiResponse>> {
    let detail: UserDetail = crate::service::user::find_by_id(&state.db, id).await?;
    Ok(Json(ApiResponse::ok(detail)))
}

///
/// 更新用户
///
pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<u64>,
    Json(param): Json<UserUpdateParam>,
) -> AppResult<Json<ApiResponse>> {
    crate::service::user::update(&state.db, id, param).await?;
    Ok(Json(ApiResponse::ok_empty()))
}

///
/// 删除用户
///
pub async fn delete(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> AppResult<Json<ApiResponse>> {
    crate::service::user::delete(&state.db, id).await?;
    Ok(Json(ApiResponse::ok_empty()))
}

///
/// 批量删除用户
///
pub async fn batch_delete(
    State(state): State<AppState>,
    Json(param): Json<UserBatchDeleteParam>,
) -> AppResult<Json<ApiResponse>> {
    let deleted = crate::service::user::batch_delete(&state.db, param).await?;
    Ok(Json(ApiResponse::ok(json!({ "deleted": deleted }))))
}
