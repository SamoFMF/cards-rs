pub mod print;

use crate::PlayerId;
use crate::audience::TargetedEvent;
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fmt::Debug;
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GameId(pub Uuid);

#[derive(Clone, Debug, Serialize)]
pub struct GameMetadata {
    pub name: &'static str,
    pub capacity: usize,
}

// todo: after error handling, check these associated types again - perhaps Debug is redundant on some?
pub trait Game: Send + Sync + 'static {
    type Move: Clone + Debug + for<'de> Deserialize<'de> + Send + 'static;
    type Event: Clone + Serialize + Send + 'static;
    type State: Clone + Debug + Serialize + Send + 'static;
    type Error: Error;

    fn metadata(&self) -> GameMetadata;
    fn new() -> Self;
    fn start(
        &mut self,
        players: Vec<PlayerId>,
    ) -> Result<Vec<TargetedEvent<Self::Event>>, Self::Error>;
    fn apply_move(
        &mut self,
        player: PlayerId,
        mv: Self::Move,
    ) -> Result<Vec<TargetedEvent<Self::Event>>, Self::Error>; // todo: this currently works even if the game has not yet started
    fn get_state(&self) -> Self::State; // todo: make this optional? And return None if game has not yet started? Or maybe apply this logic at the RoomActor level?
    fn is_over(&self) -> bool;
}
