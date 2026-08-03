use tower_http::trace::TraceLayer;
use utoipa::OpenApi;
use utoipa_scalar::{Scalar, Servable};

use crate::app::AppState;
use crate::auth::middleware::auth_middleware;
use crate::openapi::ApiDoc;

pub mod auth;
pub mod menu;
pub mod role;
pub mod user;

pub fn app(state: AppState) -> axum::Router {
    // Scalar 文档 UI，内联嵌入 OpenAPI spec，访问 /docs 即可查看
    let docs: axum::Router<AppState> = Scalar::with_url("/docs", ApiDoc::openapi()).into();

    // 受保护路由统一挂鉴权中间件（认证 + 注入 AuthUser/Permissions）
    let auth_layer = axum::middleware::from_fn_with_state(state.clone(), auth_middleware);
    let protected = axum::Router::new()
        .nest("/user", crate::route::user::api())
        .nest("/role", crate::route::role::api())
        .nest("/menu", crate::route::menu::api())
        .layer(auth_layer);

    axum::Router::new()
        .nest("/auth", crate::route::auth::api()) // 公开：login / refresh
        .merge(protected)
        .merge(docs) // 公开：Scalar 文档
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
