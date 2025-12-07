use crate::service::game;
use crate::state::AppState;
use axum::extract::{Path, State};
use axum::Json;
use cards_core::game::{Game, GameMetadata};
use cards_core::room::RoomId;
use std::sync::Arc;

pub async fn get_metadata<G: Game>(
    Path(room_id): Path<RoomId>,
    State(state): State<Arc<AppState<G>>>,
) -> Json<Option<GameMetadata>> {
    Json(game::get_metadata(room_id, state).await)
}

pub async fn get_snapshot<G: Game>(
    Path(room_id): Path<RoomId>,
    State(state): State<Arc<AppState<G>>>,
) -> Json<Option<G::State>> {
    Json(game::get_snapshot(room_id, state).await)
}
