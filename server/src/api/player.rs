use crate::service::player;
use crate::state::AppState;
use axum::extract::{Path, State};
use axum::Json;
use cards_core::player::summary::PlayerSummary;
use cards_core::PlayerId;
use std::sync::Arc;

pub async fn get_player(
    Path(player_id): Path<PlayerId>,
    State(state): State<Arc<AppState>>,
) -> Json<Option<PlayerSummary>> {
    Json(player::get_player(player_id, state).await)
}

pub async fn get_players(State(state): State<Arc<AppState>>) -> Json<Vec<PlayerSummary>> {
    Json(player::get_players(state).await)
}
