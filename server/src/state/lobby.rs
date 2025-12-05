use crate::model::lobby::command::LobbyCommand;
use crate::model::lobby::event::LobbyEvent;
use tokio::sync::mpsc;

pub struct LobbyState {
    pub command_tx: mpsc::Sender<LobbyCommand>,
    pub event_tx: mpsc::Sender<LobbyEvent>,
}
