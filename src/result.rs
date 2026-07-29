use serde::Serialize;
use serde_json::{Value, json};
use utoipa::ToSchema;

/// 统一响应结构：`{ code, message, data }`，code=0 表示成功
#[derive(Debug, Serialize, ToSchema)]
pub struct ApiResponse {
    pub code: i32,
    pub message: String,
    pub data: Value,
}

impl ApiResponse {
    /// 成功并携带数据
    pub fn ok<T: Serialize>(data: T) -> Self {
        Self {
            code: 0,
            message: "success".into(),
            data: serde_json::to_value(data).unwrap_or(Value::Null),
        }
    }

    /// 成功但无数据
    pub fn ok_empty() -> Self {
        Self {
            code: 0,
            message: "success".into(),
            data: json!({}),
        }
    }
}
