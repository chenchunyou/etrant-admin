use axum::routing::post;

use crate::{app::AppState, handler::auth};

pub fn api() -> axum::Router<AppState> {
    axum::Router::new()
        .route("/login", post(auth::login))
        .route("/refresh", post(auth::refresh))
}
