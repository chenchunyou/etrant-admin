use utoipa::OpenApi;

use crate::handler::{auth, menu, role, user};
use crate::result::{ApiErrorResponse, Empty};
use crate::view::auth::{LoginParam, LoginResult, LoginUser, RefreshParam, RefreshResult};
use crate::view::common::DeletedResult;
use crate::view::menu::{
    MenuCreateParam, MenuDetail, MenuListItem, MenuTreeNode, MenuType, MenuUpdateParam,
    UserMenuResult,
};
use crate::view::role::{
    RoleBatchDeleteParam, RoleCreateParam, RoleDetail, RoleListItem, RoleMenusParam,
    RoleUpdateParam,
};
use crate::view::user::{
    UserBatchDeleteParam, UserCreateParam, UserDetail, UserListItem, UserUpdateParam,
};

/// 聚合所有接口与 schema 的 OpenAPI 文档定义
#[derive(OpenApi)]
#[openapi(
    info(
        title = "uqubang-admin 接口文档",
        version = "0.1.0",
        description = "uqubang 后台管理服务接口"
    ),
    paths(
        auth::login,
        auth::refresh,
        user::list,
        user::create,
        user::detail,
        user::update,
        user::delete,
        user::batch_delete,
        role::list,
        role::create,
        role::detail,
        role::update,
        role::delete,
        role::batch_delete,
        role::assign_menus,
        menu::list,
        menu::tree,
        menu::current_user_menus,
        menu::create,
        menu::detail,
        menu::update,
        menu::delete,
    ),
    components(schemas(
        LoginParam,
        LoginResult,
        LoginUser,
        RefreshParam,
        RefreshResult,
        UserListItem,
        UserDetail,
        UserCreateParam,
        UserUpdateParam,
        UserBatchDeleteParam,
        RoleListItem,
        RoleDetail,
        RoleCreateParam,
        RoleUpdateParam,
        RoleBatchDeleteParam,
        RoleMenusParam,
        MenuListItem,
        MenuDetail,
        MenuTreeNode,
        UserMenuResult,
        MenuCreateParam,
        MenuUpdateParam,
        MenuType,
        DeletedResult,
        Empty,
        ApiErrorResponse,
    )),
    tags(
        (name = "auth", description = "认证"),
        (name = "user", description = "用户管理"),
        (name = "role", description = "角色管理"),
        (name = "menu", description = "菜单管理"),
    )
)]
pub struct ApiDoc;
