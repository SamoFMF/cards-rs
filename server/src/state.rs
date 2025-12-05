pub mod lobby;
pub mod room;

use crate::state::lobby::LobbyState;
use crate::state::room::RoomSenders;
use cards_core::{
    PlayerId,
    room::{RoomId, RoomSummary},
};
use dashmap::DashMap;
use protocol::message::ServerMessage;
use tokio::sync::mpsc;

pub struct AppState {
    pub connections: DashMap<PlayerId, mpsc::UnboundedSender<ServerMessage<(), RoomSummary>>>,
    pub lobby: LobbyState,
    pub rooms: DashMap<RoomId, RoomSenders>,
}

impl AppState {
    pub fn new(lobby: LobbyState) -> Self {
        Self {
            connections: DashMap::new(),
            lobby,
            rooms: DashMap::new(),
        }
    }
}
