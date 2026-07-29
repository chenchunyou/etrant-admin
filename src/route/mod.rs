use tower_http::trace::TraceLayer;

use crate::app::AppState;

pub mod role;
pub mod user;

pub fn app(state: AppState) -> axum::Router {
    axum::Router::new()
        .nest("/user", crate::route::user::api())
        .nest("/role", crate::route::role::api())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
