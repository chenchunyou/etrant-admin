use axum::routing::{delete, get, post, put};

use crate::{app::AppState, handler::user};

pub fn api() -> axum::Router<AppState> {
    axum::Router::new()
        .route("/", get(user::list).merge(post(user::create)))
        .route(
            "/{id}",
            get(user::detail)
                .merge(put(user::update))
                .merge(delete(user::delete)),
        )
        .route("/batch-delete", post(user::batch_delete))
}
