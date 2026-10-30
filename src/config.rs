use std::time::Duration;

use anyhow::{Context, Result};

/// 应用配置，统一从环境变量读取
#[derive(Debug, Clone)]
pub struct Config {
    pub server: ServerConfig,
    pub db: DbConfig,
    pub auth: AuthConfig,
    pub log: LogConfig,
    pub market: MarketConfig,
}

/// 币安合约行情
#[derive(Debug, Clone)]
pub struct MarketConfig {
    /// 访问币安 WebSocket 的代理，例如 `http://127.0.0.1:7890`
    pub proxy_url: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone)]
pub struct DbConfig {
    pub url: String,
    pub max_connections: u32,
    pub min_connections: u32,
    pub connect_timeout: Duration,
    pub acquire_timeout: Duration,
    pub idle_timeout: Duration,
    pub max_lifetime: Duration,
}

/// 日志配置
#[derive(Debug, Clone)]
pub struct LogConfig {
    /// 应用日志级别（tracing）
    pub level: tracing::Level,
    /// 是否输出 sqlx 执行的 SQL
    pub sqlx_logging: bool,
    /// sqlx SQL 日志级别
    pub sqlx_logging_level: log::LevelFilter,
}

/// JWT 认证配置
#[derive(Debug, Clone)]
pub struct AuthConfig {
    /// JWT 签名密钥
    pub jwt_secret: String,
    /// access token 有效期（秒）
    pub access_expire_secs: i64,
    /// refresh token 有效期（秒）
    pub refresh_expire_secs: i64,
}

impl Config {
    /// 从环境变量构建配置，缺失项使用默认值；`DATABASE_URL` 与 `JWT_SECRET` 为必填
    pub fn from_env() -> Result<Self> {
        let url = std::env::var("DATABASE_URL").context("缺少环境变量 DATABASE_URL")?;
        let jwt_secret = std::env::var("JWT_SECRET").context("缺少环境变量 JWT_SECRET")?;

        Ok(Self {
            server: ServerConfig {
                host: env_or("SERVER_HOST", "0.0.0.0"),
                port: env_parse_or("SERVER_PORT", 3000),
            },
            db: DbConfig {
                url,
                max_connections: env_parse_or("DB_MAX_CONNECTIONS", 10),
                min_connections: env_parse_or("DB_MIN_CONNECTIONS", 5),
                connect_timeout: Duration::from_secs(env_parse_or("DB_CONNECT_TIMEOUT_SECS", 3)),
                acquire_timeout: Duration::from_secs(env_parse_or("DB_ACQUIRE_TIMEOUT_SECS", 3)),
                idle_timeout: Duration::from_secs(env_parse_or("DB_IDLE_TIMEOUT_SECS", 30)),
                max_lifetime: Duration::from_secs(env_parse_or("DB_MAX_LIFETIME_SECS", 300)),
            },
            auth: AuthConfig {
                jwt_secret,
                access_expire_secs: env_parse_or("JWT_ACCESS_EXPIRE_SECS", 1800),
                refresh_expire_secs: env_parse_or("JWT_REFRESH_EXPIRE_SECS", 604800),
            },
            log: LogConfig {
                level: env_parse_level_or("LOG_LEVEL", tracing::Level::DEBUG),
                sqlx_logging: env_parse_level_or("SQLX_LOGGING", true),
                sqlx_logging_level: env_parse_level_or("SQLX_LOG_LEVEL", log::LevelFilter::Debug),
            },
            market: MarketConfig {
                proxy_url: std::env::var("BINANCE_PROXY_URL")
                    .ok()
                    .filter(|value| !value.is_empty()),
            },
        })
    }
}

impl AuthConfig {
    /// 派生 JWT 配置。
    ///
    /// access 与 refresh 使用独立密钥：优先读 `JWT_ACCESS_SECRET` / `JWT_REFRESH_SECRET`，
    /// 未单独配置时由 `JWT_SECRET` 派生（后缀区分），保持单密钥的配置习惯。
    pub fn jwt_config(&self) -> crate::auth::JwtConfig {
        crate::auth::JwtConfig {
            access_secret: env_or("JWT_ACCESS_SECRET", &format!("{}:access", self.jwt_secret)),
            refresh_secret: env_or(
                "JWT_REFRESH_SECRET",
                &format!("{}:refresh", self.jwt_secret),
            ),
            access_ttl: Duration::from_secs(self.access_expire_secs as u64),
            refresh_ttl: Duration::from_secs(self.refresh_expire_secs as u64),
            issuer: "etrant-admin".to_string(),
        }
    }
}

/// 读取字符串环境变量，缺失时回退到默认值
fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

/// 读取可解析的环境变量，缺失或解析失败时回退到默认值
fn env_parse_or<T: std::str::FromStr>(key: &str, default: T) -> T {
    std::env::var(key)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

/// 读取日志级别类环境变量（大小写不敏感），缺失或解析失败时回退到默认值
fn env_parse_level_or<T: std::str::FromStr>(key: &str, default: T) -> T {
    std::env::var(key)
        .ok()
        .and_then(|v| v.to_ascii_lowercase().parse().ok())
        .unwrap_or(default)
}
