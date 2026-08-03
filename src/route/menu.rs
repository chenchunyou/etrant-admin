use axum::routing::{delete, get, post, put};

use crate::auth::middleware::require;
use crate::{app::AppState, handler::menu};

pub fn api() -> axum::Router<AppState> {
    axum::Router::new()
        .route(
            "/",
            get(menu::list)
                .layer(require!("menu:list"))
                .merge(post(menu::create).layer(require!("menu:create"))),
        )
        .route("/tree", get(menu::tree).layer(require!("menu:list")))
        .route("/me", get(menu::current_user_menus))
        .route(
            "/{id}",
            get(menu::detail)
                .layer(require!("menu:list"))
                .merge(put(menu::update).layer(require!("menu:update")))
                .merge(delete(menu::delete).layer(require!("menu:delete"))),
        )
}
