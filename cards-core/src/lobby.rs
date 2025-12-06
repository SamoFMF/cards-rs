pub mod simple;

use crate::PlayerId;
use crate::room::{RoomId, RoomSummary};

pub trait Lobby: Send + Sync + 'static {
    fn join(&mut self, player: PlayerId) -> bool;
    fn leave(&mut self, player: &PlayerId) -> bool;
    fn add_room(&mut self, id: RoomId, summary: RoomSummary);
    fn remove_room(&mut self, id: &RoomId) -> Option<RoomSummary>;
    fn list_rooms(&self) -> Vec<&RoomSummary>;
    fn contains_room(&self, id: &RoomId) -> bool;
    fn get_room(&self, room: &RoomId) -> Option<&RoomSummary>;
    fn get_room_mut(&mut self, room: &RoomId) -> Option<&mut RoomSummary>;
    fn insert_player(&mut self, player: PlayerId) -> bool;
    fn get_players(&self) -> Vec<&PlayerId>;
    fn remove_player(&mut self, player: &PlayerId) -> bool;
}
