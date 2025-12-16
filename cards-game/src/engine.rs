use crate::card::Card;
use crate::r#move::Move;

pub trait GameEngine {
    type Card: Card;
    type Move: Move<Self::Card>;
    type Event;
    type Snapshot;

    fn create() -> Self;
    fn start(&mut self) -> Vec<Self::Event>;
    fn apply_move(&mut self, player: usize, mv: Self::Move) -> Vec<Self::Event>;
    fn get_snapshot(&self) -> Self::Snapshot;
    fn is_over(&self) -> bool;
}
