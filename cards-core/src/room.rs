pub mod command;
pub mod simple;

use crate::PlayerId;
use crate::game::Game;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RoomId(pub Uuid);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum RoomStatus {
    Pending,
    Active,
    Finished,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RoomSummary {
    pub id: RoomId,
    pub owner: PlayerId,
    pub players: Vec<PlayerId>,
    pub capacity: usize,
    pub status: RoomStatus,
}

pub trait Room: Send + Sync + 'static {
    type Game: Game;

    fn open(owner: PlayerId) -> Self;
    fn close(&mut self, player_id: Option<PlayerId>) -> bool;
    fn id(&self) -> RoomId;
    fn owner(&self) -> PlayerId;
    fn players(&self) -> &[PlayerId];
    fn status(&self) -> RoomStatus;
    fn join(&mut self, player: PlayerId) -> bool;
    fn leave(&mut self, player: PlayerId) -> bool;
    fn start_game(&mut self, player: PlayerId) -> bool;
    fn game(&self) -> &Self::Game;
    fn game_mut(&mut self) -> &mut Self::Game;
}

impl<R: Room> From<&R> for RoomSummary {
    fn from(room: &R) -> Self {
        Self {
            id: room.id(),
            owner: room.owner(),
            players: room.players().to_vec(),
            capacity: room.game().metadata().capacity,
            status: room.status(),
        }
    }
}
