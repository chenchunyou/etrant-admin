use axum::routing::{delete, get, post, put};

use crate::auth::middleware::require;
use crate::{app::AppState, handler::user};

pub fn api() -> axum::Router<AppState> {
    axum::Router::new()
        .route(
            "/",
            get(user::list)
                .layer(require!("user:list"))
                .merge(post(user::create).layer(require!("user:create"))),
        )
        .route(
            "/{id}",
            get(user::detail)
                .layer(require!("user:list"))
                .merge(put(user::update).layer(require!("user:update")))
                .merge(delete(user::delete).layer(require!("user:delete"))),
        )
        .route(
            "/batch-delete",
            post(user::batch_delete).layer(require!("user:delete")),
        )
}
