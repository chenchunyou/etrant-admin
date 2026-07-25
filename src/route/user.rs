use axum::routing::get;

use crate::{app::AppState, handler::user};

pub fn api() -> axum::Router<AppState> {
    axum::Router::new().route("/", get(user::list).post(user::create))
}
