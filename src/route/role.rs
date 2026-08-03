use axum::routing::{delete, get, post, put};

use crate::auth::middleware::require;
use crate::{app::AppState, handler::role};

pub fn api() -> axum::Router<AppState> {
    axum::Router::new()
        .route(
            "/",
            get(role::list)
                .layer(require!("role:list"))
                .merge(post(role::create).layer(require!("role:create"))),
        )
        .route(
            "/{id}",
            get(role::detail)
                .layer(require!("role:list"))
                .merge(put(role::update).layer(require!("role:update")))
                .merge(delete(role::delete).layer(require!("role:delete"))),
        )
        .route(
            "/batch-delete",
            post(role::batch_delete).layer(require!("role:delete")),
        )
        .route(
            "/{id}/menus",
            put(role::assign_menus).layer(require!("role:assign-menus")),
        )
}
