use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

/// 分页查询参数
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct PageQuery {
    #[serde(default = "default_page")]
    pub page: u64,
    #[serde(default = "default_page_size")]
    pub page_size: u64,
}

fn default_page() -> u64 {
    1
}
fn default_page_size() -> u64 {
    20
}

impl PageQuery {
    pub fn offset(&self) -> u64 {
        self.page.saturating_sub(1) * self.page_size
    }
    pub fn limit(&self) -> u64 {
        self.page_size
    }
}

/// 分页结果
#[derive(Debug, Serialize, ToSchema)]
pub struct PageResult<T: Serialize> {
    pub list: Vec<T>,
    pub total: u64,
    pub page: u64,
    pub page_size: u64,
}

impl<T: Serialize> PageResult<T> {
    pub fn new(list: Vec<T>, total: u64, q: &PageQuery) -> Self {
        Self {
            list,
            total,
            page: q.page,
            page_size: q.page_size,
        }
    }
}

/// 批量删除结果
#[derive(Debug, Serialize, ToSchema)]
pub struct DeletedResult {
    pub deleted: u64,
}
