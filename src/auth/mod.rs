pub mod middleware;

use std::collections::HashSet;

use axum::{
    extract::FromRequestParts,
    http::{StatusCode, request::Parts},
};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};

use crate::error::AppError;
/// access token 类型标识
pub const TOKEN_TYPE_ACCESS: &str = "access";
/// refresh token 类型标识
pub const TOKEN_TYPE_REFRESH: &str = "refresh";

/// JWT 载荷：仅包含用户 id、过期时间与 token 类型，不携带任何权限信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    /// 用户 id
    pub sub: u64,
    /// 过期时间（Unix 秒）
    pub exp: usize,
    /// token 类型：access / refresh
    pub t_type: String,
}

/// 签发 token：将 user_id 与过期时间编码为 JWT
pub fn encode_token(
    user_id: u64,
    t_type: &str,
    secret: &str,
    expire_secs: i64,
) -> Result<String, AppError> {
    let exp = (sea_orm::sqlx::types::chrono::Utc::now().timestamp() + expire_secs) as usize;
    let claims = Claims {
        sub: user_id,
        exp,
        t_type: t_type.to_string(),
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| {
        tracing::error!(error = ?e, "encode token failed");
        AppError::Internal(anyhow::anyhow!("签发 token 失败"))
    })
}

/// 校验并解码 token：校验签名、有效期与 token 类型是否匹配
pub fn decode_token(token: &str, secret: &str, expected_t_type: &str) -> Result<Claims, AppError> {
    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|e| {
        tracing::warn!(error = ?e, "decode token failed");
        AppError::Unauthorized
    })?;
    if token_data.claims.t_type != expected_t_type {
        // 防止 refresh 当 access 用、反之亦然
        return Err(AppError::Unauthorized);
    }
    Ok(token_data.claims)
}

/// 当前登录用户，由鉴权中间件注入到 request extension，handler 通过提取器获取
#[derive(Debug, Clone, Copy)]
pub struct AuthUser(pub u64);

/// 从 request extension 提取当前登录用户 id；未鉴权（中间件未挂载或未通过）时返回 401
impl<S: Send + Sync> FromRequestParts<S> for AuthUser {
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<AuthUser>()
            .copied()
            .ok_or(StatusCode::UNAUTHORIZED)
    }
}

/// 当前登录用户持有的权限码集合，由 auth_middleware 注入 request extension，
/// 供路由层 require layer 校验（不携带任何权限信息之外的语义）
#[derive(Debug, Clone, Default)]
pub struct Permissions(pub HashSet<String>);

impl Permissions {
    /// 是否持有指定权限码
    pub fn contains(&self, code: &str) -> bool {
        self.0.contains(code)
    }
}
