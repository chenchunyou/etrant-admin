use anyhow::Context;
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter};

use crate::auth::{decode_token, encode_token, TOKEN_TYPE_ACCESS, TOKEN_TYPE_REFRESH};
use crate::config::AuthConfig;
use crate::entity::user;
use crate::error::{AppError, AppResult};
use crate::view::auth::{
    LoginParam, LoginResult, LoginUser, RefreshParam, RefreshResult,
};

///
/// 登录：校验用户名密码，签发 access + refresh 双 token
///
pub async fn login(
    db: &DatabaseConnection,
    auth: &AuthConfig,
    param: LoginParam,
) -> AppResult<LoginResult> {
    // 用户名不存在与密码错误统一提示，避免泄露用户是否存在
    let u = user::Entity::find()
        .filter(user::Column::Username.eq(&param.username))
        .one(db)
        .await?
        .ok_or_else(|| AppError::Biz(401, "用户名或密码错误".into()))?;

    // bcrypt::verify 是 CPU 密集型同步操作，放阻塞线程池，避免阻塞 tokio 运行时
    let password = param.password;
    let hash = u.password.clone();
    let verified = tokio::task::spawn_blocking(move || bcrypt::verify(password, &hash))
        .await
        .context("密码校验任务执行失败")?
        .map_err(|e| {
            tracing::error!(error = ?e, "bcrypt verify failed");
            AppError::Internal(anyhow::anyhow!("密码校验失败"))
        })?;
    if !verified {
        return Err(AppError::Biz(401, "用户名或密码错误".into()));
    }

    // 签发双 token
    let access_token = encode_token(
        u.id,
        TOKEN_TYPE_ACCESS,
        &auth.jwt_secret,
        auth.access_expire_secs,
    )?;
    let refresh_token = encode_token(
        u.id,
        TOKEN_TYPE_REFRESH,
        &auth.jwt_secret,
        auth.refresh_expire_secs,
    )?;

    Ok(LoginResult {
        access_token,
        refresh_token,
        access_expires_in: auth.access_expire_secs,
        user: LoginUser {
            id: u.id,
            username: u.username,
            name: u.name,
        },
    })
}

///
/// 刷新：用 refresh token 换取新的 access token，refresh token 不滚动
///
pub async fn refresh(
    db: &DatabaseConnection,
    auth: &AuthConfig,
    param: RefreshParam,
) -> AppResult<RefreshResult> {
    // 校验 refresh token（类型必须为 refresh）
    let claims = decode_token(&param.refresh_token, &auth.jwt_secret, TOKEN_TYPE_REFRESH)?;

    // 校验用户仍存在
    let exists = user::Entity::find_by_id(claims.sub)
        .one(db)
        .await?
        .is_some();
    if !exists {
        return Err(AppError::Unauthorized);
    }

    // 签发新 access token，并滚动续期 refresh token（重置为完整有效期，活跃用户不被踢下线）
    let access_token =
        encode_token(claims.sub, TOKEN_TYPE_ACCESS, &auth.jwt_secret, auth.access_expire_secs)?;
    let refresh_token = encode_token(
        claims.sub,
        TOKEN_TYPE_REFRESH,
        &auth.jwt_secret,
        auth.refresh_expire_secs,
    )?;

    Ok(RefreshResult {
        access_token,
        refresh_token,
        access_expires_in: auth.access_expire_secs,
    })
}
