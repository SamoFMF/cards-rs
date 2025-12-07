use crate::service::player;
use crate::state::AppState;
use axum::extract::{Path, State};
use axum::Json;
use cards_core::player::summary::PlayerSummary;
use cards_core::PlayerId;
use std::sync::Arc;
use cards_core::game::Game;

pub async fn get_player<G: Game>(
    Path(player_id): Path<PlayerId>,
    State(state): State<Arc<AppState<G>>>,
) -> Json<Option<PlayerSummary>> {
    Json(player::get_player(player_id, state).await)
}

pub async fn get_players<G: Game>(State(state): State<Arc<AppState<G>>>) -> Json<Vec<PlayerSummary>> {
    Json(player::get_players(state).await)
}
