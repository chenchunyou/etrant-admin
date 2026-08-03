use sea_orm::sqlx::types::chrono::{self, FixedOffset};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

// 角色列表项
#[derive(Serialize, ToSchema)]
pub struct RoleListItem {
    /// 角色 id
    id: u64,
    /// 角色名称
    name: String,
    /// 角色编码，全局唯一
    code: String,
    /// 描述
    description: Option<String>,
    /// 创建时间
    created_at: chrono::DateTime<FixedOffset>,
    /// 更新时间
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
    /// 角色 id
    id: u64,
    /// 角色名称
    name: String,
    /// 角色编码，全局唯一
    code: String,
    /// 描述
    description: Option<String>,
    /// 创建时间
    created_at: chrono::DateTime<FixedOffset>,
    /// 更新时间
    updated_at: chrono::DateTime<FixedOffset>,
    /// 角色拥有的菜单 id 列表
    pub menu_ids: Vec<u64>,
}

impl From<crate::entity::role::ModelEx> for RoleDetail {
    fn from(model: crate::entity::role::ModelEx) -> Self {
        RoleDetail {
            id: model.id,
            name: model.name,
            code: model.code,
            description: model.description,
            created_at: model.created_at,
            updated_at: model.updated_at,
            menu_ids: model.menus.into_iter().map(|m| m.id).collect(),
        }
    }
}

// 通过 Entity Loader 加载关联后的角色，转换为列表项（用于查询用户拥有的角色）
impl From<crate::entity::role::ModelEx> for RoleListItem {
    fn from(model: crate::entity::role::ModelEx) -> Self {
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

// 创建角色参数
#[derive(Deserialize, ToSchema)]
pub struct RoleCreateParam {
    /// 角色名称
    pub name: String,
    /// 角色编码，全局唯一
    pub code: String,
    /// 描述
    pub description: Option<String>,
}

// 编辑角色参数
#[derive(Deserialize, ToSchema)]
pub struct RoleUpdateParam {
    /// 角色名称
    pub name: String,
    /// 描述
    pub description: Option<String>,
}

// 批量删除角色参数
#[derive(Deserialize, ToSchema)]
pub struct RoleBatchDeleteParam {
    /// 待删除的角色 id 列表，不可为空
    pub ids: Vec<u64>,
}

// 角色分配菜单参数
#[derive(Deserialize, ToSchema)]
pub struct RoleMenusParam {
    /// 菜单 id 列表，覆盖式：替换原有菜单，空列表表示清空
    pub menu_ids: Vec<u64>,
}
