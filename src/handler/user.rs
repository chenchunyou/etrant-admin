use crate::{
    app::AppState,
    error::AppResult,
    result::{ApiErrorResponse, ApiResponse, Empty},
    view::{
        common::{DeletedResult, PageQuery, PageResult},
        user::{UserBatchDeleteParam, UserCreateParam, UserDetail, UserListItem, UserUpdateParam},
    },
};
use axum::{
    Json,
    extract::{Path, Query, State},
};

///
/// 查询用户列表
///
#[utoipa::path(
    get,
    path = "/user",
    params(PageQuery),
    responses(
        (status = 200, body = ApiResponse<PageResult<UserListItem>>, description = "用户分页列表"),
    ),
    tag = "user"
)]
pub async fn list(
    State(state): State<AppState>,
    Query(query): Query<PageQuery>,
) -> AppResult<Json<ApiResponse<PageResult<UserListItem>>>> {
    let page = crate::service::user::list(&state.db, &query).await?;
    Ok(Json(ApiResponse::ok(page)))
}

///
/// 创建用户
///
#[utoipa::path(
    post,
    path = "/user",
    request_body = UserCreateParam,
    responses(
        (status = 200, body = ApiResponse<Empty>, description = "创建成功"),
        (status = 409, body = ApiErrorResponse, description = "用户名已存在"),
    ),
    tag = "user"
)]
pub async fn create(
    State(state): State<AppState>,
    Json(param): Json<UserCreateParam>,
) -> AppResult<Json<ApiResponse<Empty>>> {
    crate::service::user::create(&state.db, param).await?;
    Ok(Json(ApiResponse::ok(Empty {})))
}

///
/// 查询用户详情
///
#[utoipa::path(
    get,
    path = "/user/{id}",
    params(("id" = u64, Path, description = "用户 id")),
    responses(
        (status = 200, body = ApiResponse<UserDetail>, description = "用户详情"),
        (status = 404, body = ApiErrorResponse, description = "用户不存在"),
    ),
    tag = "user"
)]
pub async fn detail(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> AppResult<Json<ApiResponse<UserDetail>>> {
    let detail = crate::service::user::find_by_id(&state.db, id).await?;
    Ok(Json(ApiResponse::ok(detail)))
}

///
/// 更新用户
///
#[utoipa::path(
    put,
    path = "/user/{id}",
    params(("id" = u64, Path, description = "用户 id")),
    request_body = UserUpdateParam,
    responses(
        (status = 200, body = ApiResponse<Empty>, description = "更新成功"),
        (status = 404, body = ApiErrorResponse, description = "用户不存在"),
        (status = 400, body = ApiErrorResponse, description = "部分角色不存在"),
    ),
    tag = "user"
)]
pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<u64>,
    Json(param): Json<UserUpdateParam>,
) -> AppResult<Json<ApiResponse<Empty>>> {
    crate::service::user::update(&state.db, id, param).await?;
    Ok(Json(ApiResponse::ok(Empty {})))
}

///
/// 删除用户
///
#[utoipa::path(
    delete,
    path = "/user/{id}",
    params(("id" = u64, Path, description = "用户 id")),
    responses(
        (status = 200, body = ApiResponse<Empty>, description = "删除成功"),
        (status = 404, body = ApiErrorResponse, description = "用户不存在"),
    ),
    tag = "user"
)]
pub async fn delete(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> AppResult<Json<ApiResponse<Empty>>> {
    crate::service::user::delete(&state.db, id).await?;
    Ok(Json(ApiResponse::ok(Empty {})))
}

///
/// 批量删除用户
///
#[utoipa::path(
    post,
    path = "/user/batch-delete",
    request_body = UserBatchDeleteParam,
    responses(
        (status = 200, body = ApiResponse<DeletedResult>, description = "data.deleted 为实际删除条数"),
        (status = 400, body = ApiErrorResponse, description = "ids 不能为空"),
    ),
    tag = "user"
)]
pub async fn batch_delete(
    State(state): State<AppState>,
    Json(param): Json<UserBatchDeleteParam>,
) -> AppResult<Json<ApiResponse<DeletedResult>>> {
    let deleted = crate::service::user::batch_delete(&state.db, param).await?;
    Ok(Json(ApiResponse::ok(DeletedResult { deleted })))
}
