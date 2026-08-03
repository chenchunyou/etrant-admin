use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

/// 统一错误类型
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// 业务错误 (code, message)，HTTP 200，靠 code 区分
    #[error("{1}")]
    Biz(i32, String),

    #[error("未授权")]
    Unauthorized,

    #[error("禁止访问: {0}")]
    Forbidden(String),

    #[error("资源不存在")]
    NotFound,

    #[error("参数错误: {0}")]
    BadRequest(String),

    #[error("冲突: {0}")]
    Conflict(String),

    #[error("数据库错误")]
    Db(#[from] sea_orm::DbErr),

    #[error("内部错误")]
    Internal(#[from] anyhow::Error),
}

/// 统一 Result 别名
pub type AppResult<T> = Result<T, AppError>;

// 常用业务错误码
impl AppError {
    pub fn biz(code: i32, msg: impl Into<String>) -> Self {
        AppError::Biz(code, msg.into())
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, msg) = match &self {
            AppError::Biz(c, m) => (StatusCode::OK, *c, m.clone()),
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, 401, self.to_string()),
            AppError::Forbidden(m) => (StatusCode::FORBIDDEN, 403, m.clone()),
            AppError::NotFound => (StatusCode::NOT_FOUND, 404, self.to_string()),
            AppError::BadRequest(m) => (StatusCode::BAD_REQUEST, 400, m.clone()),
            AppError::Conflict(m) => (StatusCode::CONFLICT, 409, m.clone()),
            AppError::Db(e) => {
                tracing::error!(error = ?e, "database error");
                (StatusCode::INTERNAL_SERVER_ERROR, 500, "数据库错误".into())
            }
            AppError::Internal(e) => {
                tracing::error!(error = ?e, "internal error");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    500,
                    "服务器内部错误".into(),
                )
            }
        };
        (
            status,
            Json(json!({ "code": code, "message": msg, "data": null })),
        )
            .into_response()
    }
}
