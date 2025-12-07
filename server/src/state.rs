pub mod lobby;
pub mod player_registry;
pub mod room;

use crate::state::lobby::LobbyState;
use crate::state::player_registry::PlayerRegistryState;
use crate::state::room::RoomSenders;
use cards_core::{room::RoomId, PlayerId};
use dashmap::DashMap;
use protocol::message::ServerMessage;
use tokio::sync::mpsc;
use cards_core::game::Game;

pub struct AppState<G: Game> {
    pub connections: DashMap<PlayerId, mpsc::UnboundedSender<ServerMessage<G::Move>>>,
    pub lobby: LobbyState,
    pub player_registry: PlayerRegistryState,
    pub rooms: DashMap<RoomId, RoomSenders<G::State, G::Move>>,
}

impl<G: Game> AppState<G> {
    pub fn new(lobby: LobbyState, player_registry: PlayerRegistryState) -> Self {
        Self {
            connections: DashMap::new(),
            lobby,
            player_registry,
            rooms: DashMap::new(),
        }
    }
}
