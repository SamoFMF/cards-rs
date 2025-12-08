use crate::lobby::model::command::{LobbyAction, LobbyCommand};
use crate::server::state::AppState;
use cards_core::PlayerId;
use cards_core::game::Game;
use cards_core::room::RoomSummary;
use std::sync::Arc;
use tokio::sync::oneshot;
use uuid::Uuid;

pub async fn get_rooms<G: Game>(state: Arc<AppState<G>>) -> Vec<RoomSummary> {
    let (tx, rx) = oneshot::channel();

    let command = LobbyCommand {
        player_id: PlayerId(Uuid::new_v4()), // todo
        action: LobbyAction::ListRooms(tx),
    };
    state.lobby.command_tx.send(command).await.unwrap();

    rx.await.unwrap()
}
