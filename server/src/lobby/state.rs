use crate::lobby::model::command::LobbyCommand;
use crate::lobby::model::event::LobbyEvent;
use tokio::sync::mpsc;

pub struct LobbyState {
    pub command_tx: mpsc::Sender<LobbyCommand>,
    pub event_tx: mpsc::Sender<LobbyEvent>,
}
