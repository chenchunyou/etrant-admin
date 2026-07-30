use axum::routing::{get, post};

use crate::{app::AppState, handler::role};

pub fn api() -> axum::Router<AppState> {
    axum::Router::new()
        .route("/", get(role::list).post(role::create))
        .route(
            "/{id}",
            get(role::detail).put(role::update).delete(role::delete),
        )
        .route("/batch-delete", post(role::batch_delete))
}
