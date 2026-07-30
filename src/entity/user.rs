use sea_orm::{
    entity::prelude::*,
    sqlx::types::chrono::{self, FixedOffset},
};

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "user")]
pub struct Model {
    // 自增主键 id
    #[sea_orm(primary_key)]
    pub id: u64,
    // 用户名
    #[sea_orm(unique)]
    pub username: String,
    // 名称
    pub name: String,
    // 密码
    pub password: String,
    // 手机号
    pub phone_number: Option<String>,
    // 邮箱
    pub email: Option<String>,
    // 创建时间
    pub created_at: chrono::DateTime<FixedOffset>,
    // 更新时间
    pub updated_at: chrono::DateTime<FixedOffset>,
    // 用户拥有的角色（多对多，经 user_role 关联表）
    #[sea_orm(has_many, via = "user_role")]
    pub roles: HasMany<super::role::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
