use crate::model::room::event::RoomEvent;
use cards_core::room::command::RoomCommand;
use tokio::sync::mpsc;

pub struct RoomSenders {
    pub command_tx: mpsc::Sender<RoomCommand>,
    pub event_tx: mpsc::Sender<RoomEvent>,
}
