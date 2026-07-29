use serde::Serialize;
use utoipa::ToSchema;

/// 统一成功响应结构：`{ code, message, data }`，code=0 表示成功
#[derive(Debug, Serialize, ToSchema)]
pub struct ApiResponse<T: Serialize> {
    /// 业务状态码，0 表示成功，非 0 表示业务错误
    pub code: i32,
    /// 提示信息，成功时为 "success"
    pub message: String,
    /// 业务数据
    pub data: T,
}

impl<T: Serialize> ApiResponse<T> {
    /// 成功并携带数据
    pub fn ok(data: T) -> Self {
        Self {
            code: 0,
            message: "success".into(),
            data,
        }
    }
}

/// 空数据占位，序列化为 `{}`，用于无返回数据的成功响应
#[derive(Debug, Default, Serialize, ToSchema)]
pub struct Empty {}

/// 统一错误响应结构：`{ code, message, data: null }`
#[derive(Debug, Serialize, ToSchema)]
pub struct ApiErrorResponse {
    /// 业务状态码，非 0 表示业务错误
    pub code: i32,
    /// 错误提示信息
    pub message: String,
    /// 错误响应 data 恒为 null
    pub data: (),
}
