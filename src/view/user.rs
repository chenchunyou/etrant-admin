use sea_orm::sqlx::types::chrono::{self, FixedOffset};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

// 用户列表项
#[derive(Serialize, ToSchema)]
pub struct UserListItem {
    /// 用户 id
    id: u64,
    /// 登录用户名，全局唯一
    username: String,
    /// 用户名称
    name: String,
    /// 手机号
    phone_number: Option<String>,
    /// 邮箱
    email: Option<String>,
    /// 创建时间
    created_at: chrono::DateTime<FixedOffset>,
    /// 更新时间
    updated_at: chrono::DateTime<FixedOffset>,
}

impl From<crate::entity::user::Model> for UserListItem {
    fn from(model: crate::entity::user::Model) -> Self {
        UserListItem {
            id: model.id,
            username: model.username,
            name: model.name,
            phone_number: model.phone_number,
            email: model.email,
            created_at: model.created_at,
            updated_at: model.updated_at,
        }
    }
}

// 用户详情
#[derive(Serialize, ToSchema)]
pub struct UserDetail {
    /// 用户 id
    id: u64,
    /// 登录用户名，全局唯一
    username: String,
    /// 用户名称
    name: String,
    /// 手机号
    phone_number: Option<String>,
    /// 邮箱
    email: Option<String>,
    /// 创建时间
    created_at: chrono::DateTime<FixedOffset>,
    /// 更新时间
    updated_at: chrono::DateTime<FixedOffset>,
    /// 用户拥有的角色列表
    pub roles: Vec<crate::view::role::RoleListItem>,
}

impl From<crate::entity::user::ModelEx> for UserDetail {
    fn from(model: crate::entity::user::ModelEx) -> Self {
        UserDetail {
            id: model.id,
            username: model.username,
            name: model.name,
            phone_number: model.phone_number,
            email: model.email,
            created_at: model.created_at,
            updated_at: model.updated_at,
            roles: model
                .roles
                .into_iter()
                .map(crate::view::role::RoleListItem::from)
                .collect(),
        }
    }
}

// 创建用户参数
#[derive(Deserialize, ToSchema)]
pub struct UserCreateParam {
    /// 登录用户名，全局唯一
    pub username: String,
    /// 用户名称
    pub name: String,
    /// 登录密码（明文传入，服务端加密存储）
    pub password: String,
}

// 编辑用户参数
#[derive(Deserialize, ToSchema)]
pub struct UserUpdateParam {
    /// 用户名称
    pub name: String,
    /// 角色 id 列表，覆盖式：替换原有角色，空列表表示清空角色
    pub role_ids: Vec<u64>,
}

// 批量删除用户参数
#[derive(Deserialize, ToSchema)]
pub struct UserBatchDeleteParam {
    /// 待删除的用户 id 列表，不可为空
    pub ids: Vec<u64>,
}
