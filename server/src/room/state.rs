use crate::room::model::command::RoomCommand;
use crate::room::model::event::RoomEvent;
use tokio::sync::mpsc;

pub struct RoomSenders<S, M> {
    pub command_tx: mpsc::Sender<RoomCommand<S, M>>,
    pub event_tx: mpsc::Sender<RoomEvent>,
}
