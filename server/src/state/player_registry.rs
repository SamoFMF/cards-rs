use crate::model::player_registry::command::PlayerRegistryCommand;
use crate::model::player_registry::event::PlayerRegistryEvent;
use tokio::sync::mpsc;

pub struct PlayerRegistryState {
    pub command_tx: mpsc::Sender<PlayerRegistryCommand>,
    pub event_tx: mpsc::Sender<PlayerRegistryEvent>,
}
