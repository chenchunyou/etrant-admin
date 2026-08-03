use sea_orm::entity::prelude::*;

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "role_menu")]
pub struct Model {
    // 角色 id（复合主键之一，非自增）
    #[sea_orm(primary_key, auto_increment = false)]
    pub role_id: u64,
    // 菜单 id（复合主键之一，非自增）
    #[sea_orm(primary_key, auto_increment = false)]
    pub menu_id: u64,
    // 关联角色
    #[sea_orm(belongs_to, from = "role_id", to = "id")]
    pub role: BelongsTo<super::role::Entity>,
    // 关联菜单
    #[sea_orm(belongs_to, from = "menu_id", to = "id")]
    pub menu: BelongsTo<super::menu::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
