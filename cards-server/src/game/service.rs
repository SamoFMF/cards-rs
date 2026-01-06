use crate::game::model::command::GameCommand;
use crate::room::model::command::RoomCommand;
use crate::server::state::AppState;
use cards_core::game::{Game, GameMetadata};
use cards_core::room::RoomId;
use std::sync::Arc;
use tokio::sync::oneshot;

pub async fn get_metadata<G: Game>(
    room_id: RoomId,
    state: Arc<AppState<G>>,
) -> Option<GameMetadata> {
    if let Some(room) = state.rooms.get(&room_id) {
        let (tx, rx) = oneshot::channel();
        room.command_tx
            .send(RoomCommand::Game(GameCommand::Metadata(tx)))
            .await
            .unwrap();
        Some(rx.await.unwrap())
    } else {
        None
    }
}

pub async fn get_snapshot<G: Game>(room_id: RoomId, state: Arc<AppState<G>>) -> Option<G::State> {
    if let Some(room) = state.rooms.get(&room_id) {
        let (tx, rx) = oneshot::channel();
        room.command_tx
            .send(RoomCommand::Game(GameCommand::Snapshot(tx)))
            .await
            .unwrap();
        Some(rx.await.unwrap())
    } else {
        None
    }
}
