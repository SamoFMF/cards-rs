use crate::player::service;
use crate::server::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use cards_core::PlayerId;
use cards_core::game::Game;
use cards_core::player::summary::PlayerSummary;
use std::sync::Arc;

pub async fn get_player<G: Game>(
    Path(player_id): Path<PlayerId>,
    State(state): State<Arc<AppState<G>>>,
) -> Json<Option<PlayerSummary>> {
    Json(service::get_player(player_id, state).await)
}

pub async fn get_players<G: Game>(
    State(state): State<Arc<AppState<G>>>,
) -> Json<Vec<PlayerSummary>> {
    Json(service::get_players(state).await)
}
