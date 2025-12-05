use crate::PlayerId;
use crate::lobby::Lobby;
use crate::room::{RoomId, RoomSummary};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Default)]
pub struct SimpleLobby {
    pub players: HashSet<PlayerId>,
    pub rooms: HashMap<RoomId, RoomSummary>,
}

impl Lobby for SimpleLobby {
    fn join(&mut self, player: PlayerId) -> bool {
        self.players.insert(player)
    }

    fn leave(&mut self, player: &PlayerId) -> bool {
        self.players.remove(player)
    }

    fn add_room(&mut self, id: RoomId, summary: RoomSummary) {
        self.rooms.insert(id, summary);
    }

    fn remove_room(&mut self, id: &RoomId) -> Option<RoomSummary> {
        self.rooms.remove(id)
    }

    fn list_rooms(&self) -> Vec<&RoomSummary> {
        self.rooms.values().collect()
    }

    fn get_room(&self, room: &RoomId) -> Option<&RoomSummary> {
        self.rooms.get(room)
    }

    fn get_room_mut(&mut self, room: &RoomId) -> Option<&mut RoomSummary> {
        self.rooms.get_mut(room)
    }
}
