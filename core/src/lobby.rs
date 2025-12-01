pub mod simple;

use crate::PlayerId;
use crate::room::{Room, RoomId, RoomSummary};

pub trait Lobby: Send + Sync + 'static {
    type Room: Room;

    fn join(&mut self, player: PlayerId) -> bool;
    fn leave(&mut self, player: &PlayerId) -> bool;
    fn create_room(&mut self, owner: PlayerId) -> RoomId;
    fn list_rooms(&self) -> Vec<RoomSummary>;
    fn get_room(&self, room: &RoomId) -> Option<&Self::Room>;
}
