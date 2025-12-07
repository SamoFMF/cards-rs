use crate::service::room;
use crate::state::AppState;
use axum::Json;
use axum::extract::State;
use cards_core::room::RoomSummary;
use std::sync::Arc;
use cards_core::game::Game;

pub async fn get_rooms<G: Game>(State(state): State<Arc<AppState<G>>>) -> Json<Vec<RoomSummary>> {
    Json(room::get_rooms(state).await)
}
