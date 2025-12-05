pub mod print;

use crate::PlayerId;
use std::error::Error;

#[derive(Clone, Debug)]
pub struct GameMetadata {
    pub name: &'static str,
    pub capacity: usize,
}

pub trait Game: Send + Sync + 'static {
    type Move;
    type Result;
    type State;
    type Error: Error;

    fn metadata(&self) -> GameMetadata;
    fn new() -> Self;
    fn apply_move(&mut self, player: PlayerId, mv: Self::Move)
    -> Result<Self::Result, Self::Error>;
    fn get_state(&self) -> Self::State;
    fn is_over(&self) -> bool;
}
