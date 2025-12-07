use crate::model::room::event::RoomEvent;
use crate::model::room::command::RoomCommand;
use tokio::sync::mpsc;

pub struct RoomSenders<S, M> {
    pub command_tx: mpsc::Sender<RoomCommand<S, M>>,
    pub event_tx: mpsc::Sender<RoomEvent>,
}
