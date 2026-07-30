use sea_orm::entity::prelude::*;

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "user_role")]
pub struct Model {
    // 用户 id（复合主键之一，非自增）
    #[sea_orm(primary_key, auto_increment = false)]
    pub user_id: u64,
    // 角色 id（复合主键之一，非自增）
    #[sea_orm(primary_key, auto_increment = false)]
    pub role_id: u64,
    // 关联用户
    #[sea_orm(belongs_to, from = "user_id", to = "id")]
    pub user: BelongsTo<super::user::Entity>,
    // 关联角色
    #[sea_orm(belongs_to, from = "role_id", to = "id")]
    pub role: BelongsTo<super::role::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
