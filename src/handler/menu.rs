use crate::{
    app::AppState,
    auth::AuthUser,
    error::AppResult,
    result::{ApiErrorResponse, ApiResponse, Empty},
    view::{
        common::{PageQuery, PageResult},
        menu::{
            MenuCreateParam, MenuDetail, MenuListItem, MenuTreeNode, MenuUpdateParam,
            UserMenuResult,
        },
    },
};
use axum::{
    Json,
    extract::{Path, Query, State},
};

///
/// 查询菜单列表
///
#[utoipa::path(
    get,
    path = "/menu",
    params(PageQuery),
    responses(
        (status = 200, body = ApiResponse<PageResult<MenuListItem>>, description = "菜单分页列表"),
        (status = 401, body = ApiErrorResponse, description = "未登录"),
        (status = 403, body = ApiErrorResponse, description = "缺少 menu:list 权限"),
    ),
    tag = "menu"
)]
pub async fn list(
    State(state): State<AppState>,
    Query(query): Query<PageQuery>,
) -> AppResult<Json<ApiResponse<PageResult<MenuListItem>>>> {
    let page = crate::service::menu::list(&state.db, &query).await?;
    Ok(Json(ApiResponse::ok(page)))
}

///
/// 查询全量菜单树
///
#[utoipa::path(
    get,
    path = "/menu/tree",
    responses(
        (status = 200, body = ApiResponse<Vec<MenuTreeNode>>, description = "全量菜单树"),
        (status = 401, body = ApiErrorResponse, description = "未登录"),
        (status = 403, body = ApiErrorResponse, description = "缺少 menu:list 权限"),
    ),
    tag = "menu"
)]
pub async fn tree(
    State(state): State<AppState>,
) -> AppResult<Json<ApiResponse<Vec<MenuTreeNode>>>> {
    let tree = crate::service::menu::tree(&state.db).await?;
    Ok(Json(ApiResponse::ok(tree)))
}

///
/// 当前登录用户的菜单与权限
///
#[utoipa::path(
    get,
    path = "/menu/me",
    responses(
        (status = 200, body = ApiResponse<UserMenuResult>, description = "当前用户可见菜单树与权限码列表"),
        (status = 401, body = ApiErrorResponse, description = "未登录"),
    ),
    tag = "menu"
)]
pub async fn current_user_menus(
    State(state): State<AppState>,
    AuthUser(user_id): AuthUser,
) -> AppResult<Json<ApiResponse<UserMenuResult>>> {
    let result = crate::service::menu::current_user(&state.db, user_id).await?;
    Ok(Json(ApiResponse::ok(result)))
}

///
/// 创建菜单
///
#[utoipa::path(
    post,
    path = "/menu",
    request_body = MenuCreateParam,
    responses(
        (status = 200, body = ApiResponse<Empty>, description = "创建成功"),
        (status = 400, body = ApiErrorResponse, description = "父菜单不存在"),
        (status = 403, body = ApiErrorResponse, description = "缺少 menu:create 权限"),
    ),
    tag = "menu"
)]
pub async fn create(
    State(state): State<AppState>,
    Json(param): Json<MenuCreateParam>,
) -> AppResult<Json<ApiResponse<Empty>>> {
    crate::service::menu::create(&state.db, param).await?;
    Ok(Json(ApiResponse::ok(Empty {})))
}

///
/// 查询菜单详情
///
#[utoipa::path(
    get,
    path = "/menu/{id}",
    params(("id" = u64, Path, description = "菜单 id")),
    responses(
        (status = 200, body = ApiResponse<MenuDetail>, description = "菜单详情"),
        (status = 404, body = ApiErrorResponse, description = "菜单不存在"),
        (status = 403, body = ApiErrorResponse, description = "缺少 menu:list 权限"),
    ),
    tag = "menu"
)]
pub async fn detail(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> AppResult<Json<ApiResponse<MenuDetail>>> {
    let detail = crate::service::menu::find_by_id(&state.db, id).await?;
    Ok(Json(ApiResponse::ok(detail)))
}

///
/// 更新菜单
///
#[utoipa::path(
    put,
    path = "/menu/{id}",
    params(("id" = u64, Path, description = "菜单 id")),
    request_body = MenuUpdateParam,
    responses(
        (status = 200, body = ApiResponse<Empty>, description = "更新成功"),
        (status = 400, body = ApiErrorResponse, description = "父菜单不存在，或挂到自身/子节点下"),
        (status = 404, body = ApiErrorResponse, description = "菜单不存在"),
        (status = 403, body = ApiErrorResponse, description = "缺少 menu:update 权限"),
    ),
    tag = "menu"
)]
pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<u64>,
    Json(param): Json<MenuUpdateParam>,
) -> AppResult<Json<ApiResponse<Empty>>> {
    crate::service::menu::update(&state.db, id, param).await?;
    Ok(Json(ApiResponse::ok(Empty {})))
}

///
/// 删除菜单
///
#[utoipa::path(
    delete,
    path = "/menu/{id}",
    params(("id" = u64, Path, description = "菜单 id")),
    responses(
        (status = 200, body = ApiResponse<Empty>, description = "删除成功"),
        (status = 404, body = ApiErrorResponse, description = "菜单不存在"),
        (status = 409, body = ApiErrorResponse, description = "存在子菜单，请先删除子节点"),
        (status = 403, body = ApiErrorResponse, description = "缺少 menu:delete 权限"),
    ),
    tag = "menu"
)]
pub async fn delete(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> AppResult<Json<ApiResponse<Empty>>> {
    crate::service::menu::delete(&state.db, id).await?;
    Ok(Json(ApiResponse::ok(Empty {})))
}
