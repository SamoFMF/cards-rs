use crate::lobby::state::LobbyState;
use crate::player_registry::state::PlayerRegistryState;
use crate::room::state::RoomSenders;
use cards_core::game::Game;
use cards_core::{PlayerId, room::RoomId};
use dashmap::DashMap;
use protocol::message::ServerMessage;
use tokio::sync::mpsc;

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
