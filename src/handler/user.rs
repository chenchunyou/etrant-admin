use crate::{
    app::AppState,
    error::AppResult,
    result::ApiResponse,
    view::{
        common::{PageQuery, PageResult},
        user::{UserCreateParam, UserListItem},
    },
};
use axum::{
    Json,
    extract::{Query, State},
};

pub async fn list(
    State(state): State<AppState>,
    Query(query): Query<PageQuery>,
) -> AppResult<Json<ApiResponse>> {
    let page: PageResult<UserListItem> = crate::service::user::list(&state.db, &query).await?;
    Ok(Json(ApiResponse::ok(page)))
}

pub async fn create(
    State(state): State<AppState>,
    Json(param): Json<UserCreateParam>,
) -> AppResult<Json<ApiResponse>> {
    crate::service::user::create(&state.db, param).await?;
    Ok(Json(ApiResponse::ok_empty()))
}
