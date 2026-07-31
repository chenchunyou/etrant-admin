use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// 登录参数
#[derive(Deserialize, ToSchema)]
pub struct LoginParam {
    /// 登录用户名
    pub username: String,
    /// 登录密码（明文传入，服务端校验哈希）
    pub password: String,
}

/// 登录返回的用户基本信息
#[derive(Serialize, ToSchema)]
pub struct LoginUser {
    /// 用户 id
    pub id: u64,
    /// 登录用户名
    pub username: String,
    /// 用户名称
    pub name: String,
}

/// 登录成功响应
#[derive(Serialize, ToSchema)]
pub struct LoginResult {
    /// access token，访问受保护接口时放入 Authorization: Bearer <token>
    pub access_token: String,
    /// refresh token，用于换取新的 access token
    pub refresh_token: String,
    /// access token 有效期（秒）
    pub access_expires_in: i64,
    /// 当前登录用户信息
    pub user: LoginUser,
}

/// 刷新 token 参数
#[derive(Deserialize, ToSchema)]
pub struct RefreshParam {
    /// refresh token
    pub refresh_token: String,
}

/// 刷新 token 响应
#[derive(Serialize, ToSchema)]
pub struct RefreshResult {
    /// 新签发的 access token
    pub access_token: String,
    /// 新签发的 refresh token（滚动续期，重置为完整有效期，活跃用户不会被踢下线）
    pub refresh_token: String,
    /// access token 有效期（秒）
    pub access_expires_in: i64,
}
