use crate::model::player_registry::command::PlayerRegistryCommand;
use crate::state::AppState;
use cards_core::player::summary::PlayerSummary;
use cards_core::PlayerId;
use std::sync::Arc;
use tokio::sync::oneshot;
use cards_core::game::Game;

pub async fn get_player<G: Game>(player_id: PlayerId, state: Arc<AppState<G>>) -> Option<PlayerSummary> {
    let (tx, rx) = oneshot::channel();
    state
        .player_registry
        .command_tx
        .send(PlayerRegistryCommand::Get(player_id, tx))
        .await
        .unwrap();

    rx.await.unwrap()
}

pub async fn get_players<G: Game>(state: Arc<AppState<G>>) -> Vec<PlayerSummary> {
    let (tx, rx) = oneshot::channel();
    state
        .player_registry
        .command_tx
        .send(PlayerRegistryCommand::GetAll(tx))
        .await
        .unwrap();

    rx.await.unwrap()
}
