use sea_orm::{
    entity::prelude::*,
    sqlx::types::chrono::{self, FixedOffset},
};

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "role")]
pub struct Model {
    // 自增主键 id
    #[sea_orm(primary_key)]
    pub id: u64,
    // 名称
    pub name: String,
    // 角色编码
    #[sea_orm(unique)]
    pub code: String,
    // 描述
    pub description: Option<String>,
    // 创建时间
    pub created_at: chrono::DateTime<FixedOffset>,
    // 更新时间
    pub updated_at: chrono::DateTime<FixedOffset>,
    // 角色拥有的菜单（多对多，经 role_menu 关联表）
    #[sea_orm(has_many, via = "role_menu")]
    pub menus: HasMany<super::menu::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
