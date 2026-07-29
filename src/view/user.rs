use sea_orm::sqlx::types::chrono::{self, FixedOffset};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

// 用户列表项
#[derive(Serialize, ToSchema)]
pub struct UserListItem {
    id: u64,
    username: String,
    name: String,
    phone_number: Option<String>,
    email: Option<String>,
    created_at: chrono::DateTime<FixedOffset>,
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
    id: u64,
    username: String,
    name: String,
    phone_number: Option<String>,
    email: Option<String>,
    created_at: chrono::DateTime<FixedOffset>,
    updated_at: chrono::DateTime<FixedOffset>,
}

impl From<crate::entity::user::Model> for UserDetail {
    fn from(model: crate::entity::user::Model) -> Self {
        UserDetail {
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

// 创建用户参数
#[derive(Deserialize, ToSchema)]
pub struct UserCreateParam {
    pub username: String,
    pub name: String,
    pub password: String,
}

// 编辑用户参数
#[derive(Deserialize, ToSchema)]
pub struct UserUpdateParam {
    pub name: String,
}

// 批量删除用户参数
#[derive(Deserialize, ToSchema)]
pub struct UserBatchDeleteParam {
    pub ids: Vec<u64>,
}
