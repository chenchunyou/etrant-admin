use sea_orm::{
    entity::prelude::*,
    sqlx::types::chrono::{self, FixedOffset},
};

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "menu")]
pub struct Model {
    // 自增主键 id
    #[sea_orm(primary_key)]
    pub id: u64,
    // 父菜单 id，NULL 表示根节点
    pub parent_id: Option<u64>,
    // 显示名
    pub name: String,
    // 节点类型，存 "directory" / "menu" / "button"（见 view::menu::MenuType）
    pub menu_type: String,
    // 权限标识 / 路由 code；Button 类型即权限码（如 user:create）
    pub code: Option<String>,
    // 前端路由路径（Directory/Menu）
    pub path: Option<String>,
    // 图标
    pub icon: Option<String>,
    // 排序值，升序
    pub sort_order: i32,
    // 是否在侧边栏显示
    pub visible: bool,
    // 是否启用（禁用的菜单及其 code 不生效）
    pub status: bool,
    // 创建时间
    pub created_at: chrono::DateTime<FixedOffset>,
    // 更新时间
    pub updated_at: chrono::DateTime<FixedOffset>,
}

impl ActiveModelBehavior for ActiveModel {}
