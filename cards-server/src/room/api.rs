use crate::room::service;
use crate::server::state::AppState;
use axum::Json;
use axum::extract::State;
use cards_core::game::Game;
use cards_core::room::RoomSummary;
use std::sync::Arc;

pub async fn get_rooms<G: Game>(State(state): State<Arc<AppState<G>>>) -> Json<Vec<RoomSummary>> {
    Json(service::get_rooms(state).await)
}
