use tower_http::trace::TraceLayer;
use utoipa::OpenApi;
use utoipa_scalar::{Scalar, Servable};

use crate::app::AppState;
use crate::openapi::ApiDoc;

pub mod role;
pub mod user;
pub mod auth;

pub fn app(state: AppState) -> axum::Router {
    // Scalar 文档 UI，内联嵌入 OpenAPI spec，访问 /docs 即可查看
    let docs: axum::Router<AppState> = Scalar::with_url("/docs", ApiDoc::openapi()).into();
    axum::Router::new()
        .nest("/auth", crate::route::auth::api())
        .nest("/user", crate::route::user::api())
        .nest("/role", crate::route::role::api())
        .merge(docs)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
