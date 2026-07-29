use crate::{
    app::AppState,
    error::AppResult,
    result::ApiResponse,
    view::{
        common::{DeletedResult, PageQuery, PageResult},
        role::{RoleBatchDeleteParam, RoleCreateParam, RoleDetail, RoleListItem, RoleUpdateParam},
    },
};
use axum::{
    Json,
    extract::{Path, Query, State},
};

#[utoipa::path(
    get,
    path = "/role",
    params(PageQuery),
    responses(
        (status = 200, body = ApiResponse, description = "角色分页列表"),
    ),
    tag = "role"
)]
pub async fn list(
    State(state): State<AppState>,
    Query(query): Query<PageQuery>,
) -> AppResult<Json<ApiResponse>> {
    let page: PageResult<RoleListItem> = crate::service::role::list(&state.db, &query).await?;
    Ok(Json(ApiResponse::ok(page)))
}

#[utoipa::path(
    post,
    path = "/role",
    request_body = RoleCreateParam,
    responses(
        (status = 200, body = ApiResponse, description = "创建成功"),
        (status = 409, body = ApiResponse, description = "角色编码已存在"),
    ),
    tag = "role"
)]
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
#[utoipa::path(
    get,
    path = "/role/{id}",
    params(("id" = u64, Path, description = "角色 id")),
    responses(
        (status = 200, body = ApiResponse, description = "角色详情"),
        (status = 404, body = ApiResponse, description = "角色不存在"),
    ),
    tag = "role"
)]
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
#[utoipa::path(
    put,
    path = "/role/{id}",
    params(("id" = u64, Path, description = "角色 id")),
    request_body = RoleUpdateParam,
    responses(
        (status = 200, body = ApiResponse, description = "更新成功"),
        (status = 404, body = ApiResponse, description = "角色不存在"),
    ),
    tag = "role"
)]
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
#[utoipa::path(
    delete,
    path = "/role/{id}",
    params(("id" = u64, Path, description = "角色 id")),
    responses(
        (status = 200, body = ApiResponse, description = "删除成功"),
        (status = 404, body = ApiResponse, description = "角色不存在"),
    ),
    tag = "role"
)]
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
#[utoipa::path(
    post,
    path = "/role/batch-delete",
    request_body = RoleBatchDeleteParam,
    responses(
        (status = 200, body = ApiResponse, description = "data.deleted 为实际删除条数"),
        (status = 400, body = ApiResponse, description = "ids 不能为空"),
    ),
    tag = "role"
)]
pub async fn batch_delete(
    State(state): State<AppState>,
    Json(param): Json<RoleBatchDeleteParam>,
) -> AppResult<Json<ApiResponse>> {
    let deleted = crate::service::role::batch_delete(&state.db, param).await?;
    Ok(Json(ApiResponse::ok(DeletedResult { deleted })))
}
