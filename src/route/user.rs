use axum::routing::{get, post};

use crate::{app::AppState, handler::user};

pub fn api() -> axum::Router<AppState> {
    axum::Router::new()
        .route("/", get(user::list).post(user::create))
        .route(
            "/{id}",
            get(user::detail).put(user::update).delete(user::delete),
        )
        .route("/batch-delete", post(user::batch_delete))
}
