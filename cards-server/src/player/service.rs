use crate::player_registry::model::command::PlayerRegistryCommand;
use crate::server::state::AppState;
use cards_core::PlayerId;
use cards_core::game::Game;
use cards_core::player::summary::PlayerSummary;
use std::sync::Arc;
use tokio::sync::oneshot;

pub async fn get_player<G: Game>(
    player_id: PlayerId,
    state: Arc<AppState<G>>,
) -> Option<PlayerSummary> {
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
