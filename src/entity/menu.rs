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
    // 路径：Directory/Menu 存前端路由路径；Button 存后端接口路由模板（与 axum MatchedPath 一致，如 /user/{id}）
    pub path: Option<String>,
    // 后端接口 HTTP 方法（仅 Button，如 DELETE）；与 path 一起构成权限点
    pub method: Option<String>,
    // 图标
    pub icon: Option<String>,
    // 排序值，升序
    pub sort_order: i32,
    // 是否在导航中显示
    pub visible: bool,
    // 是否启用（禁用的菜单及其权限点不生效）
    pub status: bool,
    // 创建时间
    pub created_at: chrono::DateTime<FixedOffset>,
    // 更新时间
    pub updated_at: chrono::DateTime<FixedOffset>,
}

impl ActiveModelBehavior for ActiveModel {}
