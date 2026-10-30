use tower_http::trace::TraceLayer;
use utoipa::OpenApi;
use utoipa_scalar::{Scalar, Servable};

use crate::app::AppState;
use crate::auth::middleware::auth_guard;
use crate::openapi::ApiDoc;

pub mod auth;
pub mod market;
pub mod menu;
pub mod role;
pub mod user;

pub fn app(state: AppState) -> axum::Router {
    // Scalar 文档 UI，内联嵌入 OpenAPI spec，访问 /docs 即可查看
    let docs: axum::Router<AppState> = Scalar::with_url("/docs", ApiDoc::openapi()).into();

    // 受保护路由统一挂认证 + 鉴权中间件（按路由模板 + HTTP 方法直查业务表校验）
    let auth_layer = axum::middleware::from_fn_with_state(state.clone(), auth_guard);
    let protected = axum::Router::new()
        .nest("/user", crate::route::user::api())
        .nest("/role", crate::route::role::api())
        .nest("/menu", crate::route::menu::api())
        .layer(auth_layer);

    axum::Router::new()
        .nest("/auth", crate::route::auth::api()) // 公开：login / refresh
        .merge(crate::route::market::api()) // 公开：标记价格 WebSocket
        .merge(protected)
        .merge(docs) // 公开：Scalar 文档
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
