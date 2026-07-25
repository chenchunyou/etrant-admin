use crate::app::AppState;

pub mod user;

pub fn app(state: AppState) -> axum::Router {
    axum::Router::new()
        .nest("/user", crate::route::user::api())
        .with_state(state)
}
