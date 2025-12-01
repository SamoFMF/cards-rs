pub mod simple;

use crate::PlayerId;
use crate::game::Game;
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RoomId(pub Uuid);

#[derive(Clone, Copy, Debug)]
pub enum RoomStatus {
    Waiting,
    Active,
    Finished,
}

pub struct RoomSummary {
    pub id: RoomId,
    pub owner: PlayerId,
    pub num_players: usize,
    pub capacity: usize,
    pub status: RoomStatus,
}

pub trait Room: Send + 'static {
    type Game: Game;

    fn open(owner: PlayerId) -> Self;
    fn close(self);
    fn id(&self) -> RoomId;
    fn join(&mut self, player: PlayerId) -> bool;
    fn leave(&mut self, player: PlayerId) -> bool;
    fn status(&self) -> RoomStatus;
    fn update_status(&mut self, status: RoomStatus);
    fn game(&self) -> &Self::Game;
    fn game_mut(&mut self) -> &mut Self::Game;
}
