use crate::{
    app::AppState,
    error::AppResult,
    result::{ApiErrorResponse, ApiResponse, Empty},
    view::{
        common::{DeletedResult, PageQuery, PageResult},
        role::{
            RoleBatchDeleteParam, RoleCreateParam, RoleDetail, RoleListItem, RoleMenusParam,
            RoleUpdateParam,
        },
    },
};
use axum::{
    Json,
    extract::{Path, Query, State},
};

///
/// 查询角色列表
///
#[utoipa::path(
    get,
    path = "/role",
    params(PageQuery),
    responses(
        (status = 200, body = ApiResponse<PageResult<RoleListItem>>, description = "角色分页列表"),
    ),
    tag = "role"
)]
pub async fn list(
    State(state): State<AppState>,
    Query(query): Query<PageQuery>,
) -> AppResult<Json<ApiResponse<PageResult<RoleListItem>>>> {
    let page = crate::service::role::list(&state.db, &query).await?;
    Ok(Json(ApiResponse::ok(page)))
}

///
/// 创建角色
///
#[utoipa::path(
    post,
    path = "/role",
    request_body = RoleCreateParam,
    responses(
        (status = 200, body = ApiResponse<Empty>, description = "创建成功"),
        (status = 409, body = ApiErrorResponse, description = "角色编码已存在"),
    ),
    tag = "role"
)]
pub async fn create(
    State(state): State<AppState>,
    Json(param): Json<RoleCreateParam>,
) -> AppResult<Json<ApiResponse<Empty>>> {
    crate::service::role::create(&state.db, param).await?;
    Ok(Json(ApiResponse::ok(Empty {})))
}

///
/// 查询角色详情
///
#[utoipa::path(
    get,
    path = "/role/{id}",
    params(("id" = u64, Path, description = "角色 id")),
    responses(
        (status = 200, body = ApiResponse<RoleDetail>, description = "角色详情"),
        (status = 404, body = ApiErrorResponse, description = "角色不存在"),
    ),
    tag = "role"
)]
pub async fn detail(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> AppResult<Json<ApiResponse<RoleDetail>>> {
    let detail = crate::service::role::find_by_id(&state.db, id).await?;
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
        (status = 200, body = ApiResponse<Empty>, description = "更新成功"),
        (status = 404, body = ApiErrorResponse, description = "角色不存在"),
    ),
    tag = "role"
)]
pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<u64>,
    Json(param): Json<RoleUpdateParam>,
) -> AppResult<Json<ApiResponse<Empty>>> {
    crate::service::role::update(&state.db, id, param).await?;
    Ok(Json(ApiResponse::ok(Empty {})))
}

///
/// 删除角色
///
#[utoipa::path(
    delete,
    path = "/role/{id}",
    params(("id" = u64, Path, description = "角色 id")),
    responses(
        (status = 200, body = ApiResponse<Empty>, description = "删除成功"),
        (status = 404, body = ApiErrorResponse, description = "角色不存在"),
    ),
    tag = "role"
)]
pub async fn delete(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> AppResult<Json<ApiResponse<Empty>>> {
    crate::service::role::delete(&state.db, id).await?;
    Ok(Json(ApiResponse::ok(Empty {})))
}

///
/// 批量删除角色
///
#[utoipa::path(
    post,
    path = "/role/batch-delete",
    request_body = RoleBatchDeleteParam,
    responses(
        (status = 200, body = ApiResponse<DeletedResult>, description = "data.deleted 为实际删除条数"),
        (status = 400, body = ApiErrorResponse, description = "ids 不能为空"),
    ),
    tag = "role"
)]
pub async fn batch_delete(
    State(state): State<AppState>,
    Json(param): Json<RoleBatchDeleteParam>,
) -> AppResult<Json<ApiResponse<DeletedResult>>> {
    let deleted = crate::service::role::batch_delete(&state.db, param).await?;
    Ok(Json(ApiResponse::ok(DeletedResult { deleted })))
}

///
/// 给角色分配菜单（覆盖式）
///
#[utoipa::path(
    put,
    path = "/role/{id}/menus",
    params(("id" = u64, Path, description = "角色 id")),
    request_body = RoleMenusParam,
    responses(
        (status = 200, body = ApiResponse<Empty>, description = "分配成功"),
        (status = 400, body = ApiErrorResponse, description = "部分菜单不存在"),
        (status = 404, body = ApiErrorResponse, description = "角色不存在"),
        (status = 403, body = ApiErrorResponse, description = "缺少 role:assign-menus 权限"),
    ),
    tag = "role"
)]
pub async fn assign_menus(
    State(state): State<AppState>,
    Path(id): Path<u64>,
    Json(param): Json<RoleMenusParam>,
) -> AppResult<Json<ApiResponse<Empty>>> {
    crate::service::role::assign_menus(&state.db, id, param).await?;
    Ok(Json(ApiResponse::ok(Empty {})))
}
