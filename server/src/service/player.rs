use crate::model::player_registry::command::PlayerRegistryCommand;
use crate::state::AppState;
use cards_core::player::summary::PlayerSummary;
use cards_core::PlayerId;
use std::sync::Arc;
use tokio::sync::oneshot;

pub async fn get_player(player_id: PlayerId, state: Arc<AppState>) -> Option<PlayerSummary> {
    let (tx, rx) = oneshot::channel();
    state
        .player_registry
        .command_tx
        .send(PlayerRegistryCommand::Get(player_id, tx))
        .await
        .unwrap();

    rx.await.unwrap()
}

pub async fn get_players(state: Arc<AppState>) -> Vec<PlayerSummary> {
    let (tx, rx) = oneshot::channel();
    state
        .player_registry
        .command_tx
        .send(PlayerRegistryCommand::GetAll(tx))
        .await
        .unwrap();

    rx.await.unwrap()
}
