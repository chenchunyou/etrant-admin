use sea_orm::sqlx::types::chrono::{self, FixedOffset};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// 菜单节点类型
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum MenuType {
    /// 目录
    Directory,
    /// 菜单
    Menu,
    /// 按钮
    Button,
}

impl MenuType {
    /// 转字符串标识
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Directory => "directory",
            Self::Menu => "menu",
            Self::Button => "button",
        }
    }

    /// 是否按钮类型
    pub fn is_button(&self) -> bool {
        matches!(self, Self::Button)
    }
}

impl From<&str> for MenuType {
    fn from(s: &str) -> Self {
        match s {
            "menu" => Self::Menu,
            "button" => Self::Button,
            _ => Self::Directory,
        }
    }
}

impl From<String> for MenuType {
    fn from(s: String) -> Self {
        s.as_str().into()
    }
}

impl std::fmt::Display for MenuType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

// 菜单列表项
#[derive(Serialize, ToSchema)]
pub struct MenuListItem {
    /// 菜单 id
    id: u64,
    /// 父菜单 id，NULL 表示根节点
    parent_id: Option<u64>,
    /// 显示名
    name: String,
    /// 节点类型
    menu_type: MenuType,
    /// 路径（Directory/Menu 为前端路由，Button 为后端接口模板）
    path: Option<String>,
    /// 后端接口 HTTP 方法（仅 Button）
    method: Option<String>,
    /// 图标
    icon: Option<String>,
    /// 排序值，升序
    sort_order: i32,
    /// 是否在侧边栏显示
    visible: bool,
    /// 是否启用
    status: bool,
    /// 创建时间
    created_at: chrono::DateTime<FixedOffset>,
    /// 更新时间
    updated_at: chrono::DateTime<FixedOffset>,
}

impl From<crate::entity::menu::Model> for MenuListItem {
    fn from(m: crate::entity::menu::Model) -> Self {
        MenuListItem {
            id: m.id,
            parent_id: m.parent_id,
            name: m.name,
            menu_type: m.menu_type.as_str().into(),
            path: m.path,
            method: m.method,
            icon: m.icon,
            sort_order: m.sort_order,
            visible: m.visible,
            status: m.status,
            created_at: m.created_at,
            updated_at: m.updated_at,
        }
    }
}

// 菜单详情
#[derive(Serialize, ToSchema)]
pub struct MenuDetail {
    /// 菜单 id
    id: u64,
    /// 父菜单 id，NULL 表示根节点
    parent_id: Option<u64>,
    /// 显示名
    name: String,
    /// 节点类型
    menu_type: MenuType,
    /// 路径（Directory/Menu 为前端路由，Button 为后端接口模板）
    path: Option<String>,
    /// 后端接口 HTTP 方法（仅 Button）
    method: Option<String>,
    /// 图标
    icon: Option<String>,
    /// 排序值，升序
    sort_order: i32,
    /// 是否在侧边栏显示
    visible: bool,
    /// 是否启用
    status: bool,
    /// 创建时间
    created_at: chrono::DateTime<FixedOffset>,
    /// 更新时间
    updated_at: chrono::DateTime<FixedOffset>,
}

impl From<crate::entity::menu::Model> for MenuDetail {
    fn from(m: crate::entity::menu::Model) -> Self {
        MenuDetail {
            id: m.id,
            parent_id: m.parent_id,
            name: m.name,
            menu_type: m.menu_type.as_str().into(),
            path: m.path,
            method: m.method,
            icon: m.icon,
            sort_order: m.sort_order,
            visible: m.visible,
            status: m.status,
            created_at: m.created_at,
            updated_at: m.updated_at,
        }
    }
}

// 菜单树节点（递归）
#[derive(Serialize, ToSchema, Clone)]
pub struct MenuTreeNode {
    /// 菜单 id
    pub id: u64,
    /// 父菜单 id，NULL 表示根节点
    pub parent_id: Option<u64>,
    /// 显示名
    pub name: String,
    /// 节点类型
    pub menu_type: MenuType,
    /// 路径（Directory/Menu 为前端路由，Button 为后端接口模板）
    pub path: Option<String>,
    /// 后端接口 HTTP 方法（仅 Button）
    pub method: Option<String>,
    /// 图标
    pub icon: Option<String>,
    /// 排序值，升序
    pub sort_order: i32,
    /// 是否在侧边栏显示
    pub visible: bool,
    /// 是否启用（/menu/me 返回的均为启用节点，恒为 true）
    pub status: bool,
    /// 子节点
    #[schema(no_recursion)]
    pub children: Vec<MenuTreeNode>,
}

impl From<&crate::entity::menu::Model> for MenuTreeNode {
    fn from(m: &crate::entity::menu::Model) -> Self {
        MenuTreeNode {
            id: m.id,
            parent_id: m.parent_id,
            name: m.name.clone(),
            menu_type: m.menu_type.as_str().into(),
            path: m.path.clone(),
            method: m.method.clone(),
            icon: m.icon.clone(),
            sort_order: m.sort_order,
            visible: m.visible,
            status: m.status,
            children: Vec::new(),
        }
    }
}

// 当前用户的菜单
#[derive(Serialize, ToSchema)]
pub struct UserMenuResult {
    /// 可见菜单树（目录 + 菜单，按钮不进侧边栏；前端按树中 button 节点控制显隐）
    pub menus: Vec<MenuTreeNode>,
}

// 创建菜单参数
#[derive(Deserialize, ToSchema)]
pub struct MenuCreateParam {
    /// 父菜单 id，NULL 表示根节点
    pub parent_id: Option<u64>,
    /// 显示名
    pub name: String,
    /// 节点类型
    pub menu_type: MenuType,
    /// 路径（Directory/Menu 为前端路由，Button 为后端接口模板）
    pub path: Option<String>,
    /// 后端接口 HTTP 方法（仅 Button）
    pub method: Option<String>,
    /// 图标
    pub icon: Option<String>,
    /// 排序值，升序
    pub sort_order: i32,
    /// 是否在侧边栏显示
    pub visible: bool,
    /// 是否启用
    pub status: bool,
}

// 编辑菜单参数
#[derive(Deserialize, ToSchema)]
pub struct MenuUpdateParam {
    /// 父菜单 id，NULL 表示根节点
    pub parent_id: Option<u64>,
    /// 显示名
    pub name: String,
    /// 节点类型
    pub menu_type: MenuType,
    /// 路径（Directory/Menu 为前端路由，Button 为后端接口模板）
    pub path: Option<String>,
    /// 后端接口 HTTP 方法（仅 Button）
    pub method: Option<String>,
    /// 图标
    pub icon: Option<String>,
    /// 排序值，升序
    pub sort_order: i32,
    /// 是否在侧边栏显示
    pub visible: bool,
    /// 是否启用
    pub status: bool,
}
