use crate::{
    app::AppState,
    error::AppResult,
    result::ApiResponse,
    view::{
        common::{PageQuery, PageResult},
        role::{RoleBatchDeleteParam, RoleCreateParam, RoleDetail, RoleListItem, RoleUpdateParam},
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
    let page: PageResult<RoleListItem> = crate::service::role::list(&state.db, &query).await?;
    Ok(Json(ApiResponse::ok(page)))
}

pub async fn create(
    State(state): State<AppState>,
    Json(param): Json<RoleCreateParam>,
) -> AppResult<Json<ApiResponse>> {
    crate::service::role::create(&state.db, param).await?;
    Ok(Json(ApiResponse::ok_empty()))
}

///
/// 查询角色详情
///
pub async fn detail(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> AppResult<Json<ApiResponse>> {
    let detail: RoleDetail = crate::service::role::find_by_id(&state.db, id).await?;
    Ok(Json(ApiResponse::ok(detail)))
}

///
/// 更新角色
///
pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<u64>,
    Json(param): Json<RoleUpdateParam>,
) -> AppResult<Json<ApiResponse>> {
    crate::service::role::update(&state.db, id, param).await?;
    Ok(Json(ApiResponse::ok_empty()))
}

///
/// 删除角色
///
pub async fn delete(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> AppResult<Json<ApiResponse>> {
    crate::service::role::delete(&state.db, id).await?;
    Ok(Json(ApiResponse::ok_empty()))
}

///
/// 批量删除角色
///
pub async fn batch_delete(
    State(state): State<AppState>,
    Json(param): Json<RoleBatchDeleteParam>,
) -> AppResult<Json<ApiResponse>> {
    let deleted = crate::service::role::batch_delete(&state.db, param).await?;
    Ok(Json(ApiResponse::ok(json!({ "deleted": deleted }))))
}
