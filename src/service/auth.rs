use crate::auth::JwtService;
use anyhow::Context;
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter};

use crate::entity::user;
use crate::error::{AppError, AppResult};
use crate::view::auth::{LoginParam, LoginResult, LoginUser, RefreshParam, RefreshResult};

///
/// 登录：校验用户名密码，签发 access + refresh 双 token
///
pub async fn login(
    db: &DatabaseConnection,
    jwt: &JwtService,
    access_expire_secs: i64,
    param: LoginParam,
) -> AppResult<LoginResult> {
    // 用户名不存在与密码错误统一提示，避免泄露用户是否存在
    let u = user::Entity::find()
        .filter(user::Column::Username.eq(&param.username))
        .one(db)
        .await?
        .ok_or(AppError::Unauthorized)?;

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
        return Err(AppError::Unauthorized);
    }

    // 签发双 token（JWT sub 为用户 id 字符串）
    let pair = jwt.issue(&u.id.to_string())?;

    Ok(LoginResult {
        access_token: pair.access_token,
        refresh_token: pair.refresh_token,
        access_expires_in: access_expire_secs,
        user: LoginUser {
            id: u.id,
            username: u.username,
            name: u.name,
        },
    })
}

///
/// 刷新：用 refresh token 换取新的 token 对，refresh token 滚动续期
///
pub async fn refresh(
    db: &DatabaseConnection,
    jwt: &JwtService,
    access_expire_secs: i64,
    param: RefreshParam,
) -> AppResult<RefreshResult> {
    // 校验 refresh token（类型必须为 refresh）
    let claims = jwt.decode_refresh(&param.refresh_token)?;

    // 校验用户仍存在（已删除用户的 token 不允许换新）
    let user_id: u64 = claims.sub.parse().map_err(|_| AppError::Unauthorized)?;
    let exists = user::Entity::find_by_id(user_id).one(db).await?.is_some();
    if !exists {
        return Err(AppError::Unauthorized);
    }

    // 签发新 token 对（refresh 滚动续期，重置为完整有效期，活跃用户不被踢下线）
    let pair = jwt.issue(&claims.sub)?;

    Ok(RefreshResult {
        access_token: pair.access_token,
        refresh_token: pair.refresh_token,
        access_expires_in: access_expire_secs,
    })
}
