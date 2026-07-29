use sea_orm::sqlx::types::chrono::{self, FixedOffset};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

// 角色列表项
#[derive(Serialize, ToSchema)]
pub struct RoleListItem {
    id: u64,
    name: String,
    code: String,
    description: Option<String>,
    created_at: chrono::DateTime<FixedOffset>,
    updated_at: chrono::DateTime<FixedOffset>,
}

impl From<crate::entity::role::Model> for RoleListItem {
    fn from(model: crate::entity::role::Model) -> Self {
        RoleListItem {
            id: model.id,
            name: model.name,
            code: model.code,
            description: model.description,
            created_at: model.created_at,
            updated_at: model.updated_at,
        }
    }
}

// 角色详情
#[derive(Serialize, ToSchema)]
pub struct RoleDetail {
    id: u64,
    name: String,
    code: String,
    description: Option<String>,
    created_at: chrono::DateTime<FixedOffset>,
    updated_at: chrono::DateTime<FixedOffset>,
}

impl From<crate::entity::role::Model> for RoleDetail {
    fn from(model: crate::entity::role::Model) -> Self {
        RoleDetail {
            id: model.id,
            name: model.name,
            code: model.code,
            description: model.description,
            created_at: model.created_at,
            updated_at: model.updated_at,
        }
    }
}

// 创建角色参数
#[derive(Deserialize, ToSchema)]
pub struct RoleCreateParam {
    pub name: String,
    pub code: String,
    pub description: Option<String>,
}

// 编辑角色参数
#[derive(Deserialize, ToSchema)]
pub struct RoleUpdateParam {
    pub name: String,
    pub description: Option<String>,
}

// 批量删除角色参数
#[derive(Deserialize, ToSchema)]
pub struct RoleBatchDeleteParam {
    pub ids: Vec<u64>,
}
