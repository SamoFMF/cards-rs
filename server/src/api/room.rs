use crate::service::room;
use crate::state::AppState;
use axum::Json;
use axum::extract::State;
use cards_core::room::RoomSummary;
use std::sync::Arc;

pub async fn list_rooms(State(state): State<Arc<AppState>>) -> Json<Vec<RoomSummary>> {
    Json(room::list_rooms(state).await)
}
