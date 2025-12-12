use crate::player_registry::model::command::PlayerRegistryCommand;
use crate::player_registry::model::event::PlayerRegistryEvent;
use tokio::sync::mpsc;

pub struct PlayerRegistryState {
    pub command_tx: mpsc::Sender<PlayerRegistryCommand>,
    pub event_tx: mpsc::Sender<PlayerRegistryEvent>,
}
