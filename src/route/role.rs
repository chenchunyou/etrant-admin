use axum::routing::{delete, get, post, put};

use crate::{app::AppState, handler::role};

pub fn api() -> axum::Router<AppState> {
    axum::Router::new()
        .route("/", get(role::list).merge(post(role::create)))
        .route(
            "/{id}",
            get(role::detail)
                .merge(put(role::update))
                .merge(delete(role::delete)),
        )
        .route("/batch-delete", post(role::batch_delete))
        .route("/{id}/menus", put(role::assign_menus))
}
