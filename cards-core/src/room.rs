pub mod command;
pub mod simple;

use crate::PlayerId;
use crate::game::Game;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RoomId(pub Uuid);

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum RoomStatus {
    Waiting,
    Active,
    Finished,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RoomSummary {
    pub id: RoomId,
    pub owner: PlayerId,
    pub num_players: usize,
    pub capacity: usize,
    pub status: RoomStatus,
}

pub trait Room: Send + Sync + 'static {
    type Game: Game;

    fn open(owner: PlayerId) -> Self;
    fn close(&mut self, player_id: Option<PlayerId>) -> bool;
    fn id(&self) -> RoomId;
    fn owner(&self) -> PlayerId;
    fn num_players(&self) -> usize;
    fn status(&self) -> RoomStatus;
    fn join(&mut self, player: PlayerId) -> bool;
    fn leave(&mut self, player: PlayerId) -> bool;
    fn update_status(&mut self, status: RoomStatus);
    fn game(&self) -> &Self::Game;
    fn game_mut(&mut self) -> &mut Self::Game;
}

impl<R: Room> From<&R> for RoomSummary {
    fn from(room: &R) -> Self {
        Self {
            id: room.id(),
            owner: room.owner(),
            num_players: room.num_players(),
            capacity: room.game().metadata().capacity,
            status: room.status(),
        }
    }
}
