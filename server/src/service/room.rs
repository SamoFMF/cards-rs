use crate::model::lobby::command::{LobbyAction, LobbyCommand};
use crate::state::AppState;
use cards_core::PlayerId;
use cards_core::room::RoomSummary;
use std::sync::Arc;
use tokio::sync::oneshot;
use uuid::Uuid;

pub async fn list_rooms(state: Arc<AppState>) -> Vec<RoomSummary> {
    let (tx, rx) = oneshot::channel();

    let command = LobbyCommand {
        player_id: PlayerId(Uuid::new_v4()), // todo
        action: LobbyAction::ListRooms(tx),
    };
    state.lobby.command_tx.send(command).await.unwrap();

    rx.await.unwrap()
}
