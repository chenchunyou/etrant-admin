use axum::{Json, extract::{Query, State}};
use crate::{app::AppState, error::AppResult, result::ApiResponse, view::{common::{PageQuery, PageResult}, user::UserListItem}};

pub async fn list(
    State(state): State<AppState>,
    Query(query): Query<PageQuery>,
) -> AppResult<Json<ApiResponse>> {
    let page: PageResult<UserListItem> = crate::service::user::list(&state.db, &query).await?;
    Ok(Json(ApiResponse::ok(page)))
}