use tower_http::trace::TraceLayer;

use crate::app::AppState;

pub mod user;

pub fn app(state: AppState) -> axum::Router {
    axum::Router::new()
        .nest("/user", crate::route::user::api())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
