//! 认证授权：JWT（access + refresh 双密钥）签发与校验、用户提取器、路由守卫中间件。

pub mod middleware;

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult};

/// token 类型，claim 中区分 access / refresh
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TokenType {
    Access,
    Refresh,
}

/// JWT claims。sub 为用户 id 字符串，不携带任何权限信息（授权每次直查业务表）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    /// 过期时间（UTC 秒）
    pub exp: usize,
    /// 签发时间（UTC 秒）
    pub iat: usize,
    pub iss: String,
    pub token_type: TokenType,
}

/// 签发给客户端的 token 对（refresh 滚动续期，重置完整有效期）
#[derive(Debug, Clone)]
pub struct TokenPair {
    pub access_token: String,
    pub refresh_token: String,
}

/// JWT 配置：access 与 refresh 独立密钥，避免 refresh 被当作 access 使用
#[derive(Debug, Clone)]
pub struct JwtConfig {
    pub access_secret: String,
    pub refresh_secret: String,
    pub access_ttl: Duration,
    pub refresh_ttl: Duration,
    pub issuer: String,
}

/// JWT 签发与校验服务
#[derive(Clone)]
pub struct JwtService {
    access_enc: EncodingKey,
    refresh_enc: EncodingKey,
    access_dec: DecodingKey,
    refresh_dec: DecodingKey,
    access_ttl: Duration,
    refresh_ttl: Duration,
    issuer: String,
}

impl JwtService {
    pub fn new(config: &JwtConfig) -> Self {
        Self {
            access_enc: EncodingKey::from_secret(config.access_secret.as_bytes()),
            refresh_enc: EncodingKey::from_secret(config.refresh_secret.as_bytes()),
            access_dec: DecodingKey::from_secret(config.access_secret.as_bytes()),
            refresh_dec: DecodingKey::from_secret(config.refresh_secret.as_bytes()),
            access_ttl: config.access_ttl,
            refresh_ttl: config.refresh_ttl,
            issuer: config.issuer.clone(),
        }
    }

    fn now() -> usize {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as usize)
            .unwrap_or(0)
    }

    fn build_claims(&self, sub: &str, ttl: Duration, token_type: TokenType) -> Claims {
        let now = Self::now();
        Claims {
            sub: sub.to_string(),
            iat: now,
            exp: now + ttl.as_secs() as usize,
            iss: self.issuer.clone(),
            token_type,
        }
    }

    /// 签发 access + refresh token 对
    pub fn issue(&self, sub: &str) -> AppResult<TokenPair> {
        let access_claims = self.build_claims(sub, self.access_ttl, TokenType::Access);
        let refresh_claims = self.build_claims(sub, self.refresh_ttl, TokenType::Refresh);
        let access_token =
            jsonwebtoken::encode(&Header::default(), &access_claims, &self.access_enc)
                .map_err(jwt_err)?;
        let refresh_token =
            jsonwebtoken::encode(&Header::default(), &refresh_claims, &self.refresh_enc)
                .map_err(jwt_err)?;
        Ok(TokenPair {
            access_token,
            refresh_token,
        })
    }

    /// 校验 access token，返回 claims（类型必须为 access）
    pub fn decode(&self, token: &str) -> AppResult<Claims> {
        self.decode_with(token, TokenType::Access, &self.access_dec)
    }

    /// 校验 refresh token，返回 claims（类型必须为 refresh）
    pub fn decode_refresh(&self, token: &str) -> AppResult<Claims> {
        self.decode_with(token, TokenType::Refresh, &self.refresh_dec)
    }

    fn decode_with(&self, token: &str, expect: TokenType, key: &DecodingKey) -> AppResult<Claims> {
        let mut validation = Validation::new(Algorithm::HS256);
        // 关闭默认 60 秒 leeway，使过期时间精确生效
        validation.leeway = 0;
        validation.set_issuer(&[&self.issuer]);
        let data = jsonwebtoken::decode::<Claims>(token, key, &validation).map_err(jwt_err)?;
        if data.claims.token_type != expect {
            return Err(AppError::Unauthorized);
        }
        Ok(data.claims)
    }
}

/// token 无效 / 过期 / 类型不符统一按未授权处理
fn jwt_err(e: jsonwebtoken::errors::Error) -> AppError {
    tracing::debug!(error = ?e, "jwt decode failed");
    AppError::Unauthorized
}

/// 当前已认证用户，handler 中直接作为参数提取（由 [`middleware::auth_guard`] 注入）
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub id: u64,
}

impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<AuthUser>()
            .cloned()
            .ok_or(AppError::Unauthorized)
    }
}
