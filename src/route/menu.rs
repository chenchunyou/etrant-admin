use axum::routing::{delete, get, post, put};

use crate::{app::AppState, handler::menu};

pub fn api() -> axum::Router<AppState> {
    axum::Router::new()
        .route("/", get(menu::list).merge(post(menu::create)))
        .route("/tree", get(menu::tree))
        .route("/me", get(menu::current_user_menus))
        .route(
            "/{id}",
            get(menu::detail)
                .merge(put(menu::update))
                .merge(delete(menu::delete)),
        )
}
