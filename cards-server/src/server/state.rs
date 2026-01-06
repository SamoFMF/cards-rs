use crate::game::state::GameSenders;
use crate::lobby::state::LobbyState;
use crate::player_registry::state::PlayerRegistryState;
use crate::room::state::RoomSenders;
use crate::server::connection_manager::ConnectionManager;
use cards_core::game::{Game, GameId};
use cards_core::room::RoomId;
use dashmap::DashMap;

// todo: Can we make this <G> instead of <G: Game>?
pub struct AppState<G: Game> {
    pub connection_manager: ConnectionManager<G::Event>,
    pub lobby: LobbyState,
    pub player_registry: PlayerRegistryState,
    pub rooms: DashMap<RoomId, RoomSenders<G::State, G::Move>>,
    pub games: DashMap<GameId, GameSenders<G::State, G::Move>>,
}

impl<G: Game> AppState<G> {
    pub fn new(lobby: LobbyState, player_registry: PlayerRegistryState) -> Self {
        Self {
            connection_manager: ConnectionManager::default(),
            lobby,
            player_registry,
            rooms: DashMap::new(),
            games: DashMap::new(),
        }
    }
}
