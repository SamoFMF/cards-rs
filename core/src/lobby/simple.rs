use crate::PlayerId;
use crate::lobby::Lobby;
use crate::room::{Room, RoomId, RoomSummary};
use std::collections::{HashMap, HashSet};

pub struct SimpleLobby<R> {
    pub players: HashSet<PlayerId>,
    pub rooms: HashMap<RoomId, R>,
}

impl<R> Lobby for SimpleLobby<R>
where
    R: Room + Clone + Into<RoomSummary> + Sync,
{
    type Room = R;

    fn join(&mut self, player: PlayerId) -> bool {
        self.players.insert(player)
    }

    fn leave(&mut self, player: &PlayerId) -> bool {
        self.players.remove(player)
    }

    fn create_room(&mut self, owner: PlayerId) -> RoomId {
        let room = R::open(owner);
        let id = room.id();
        self.rooms.insert(id, room);

        id
    }

    fn list_rooms(&self) -> Vec<RoomSummary> {
        self.rooms
            .iter()
            .map(|(_, value)| value)
            .cloned()
            .map(Into::into)
            .collect()
    }

    fn get_room(&self, room: &RoomId) -> Option<&Self::Room> {
        self.rooms.get(room)
    }
}
