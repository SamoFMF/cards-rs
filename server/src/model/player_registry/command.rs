use cards_core::player::summary::PlayerSummary;
use cards_core::PlayerId;
use tokio::sync::oneshot;

pub enum PlayerRegistryCommand {
    Get(PlayerId, oneshot::Sender<Option<PlayerSummary>>),
    GetAll(oneshot::Sender<Vec<PlayerSummary>>),
}
