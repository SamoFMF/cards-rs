use crate::PlayerId;
use crate::game::{Game, GameMetadata};

#[derive(Copy, Clone, Debug)]
pub struct PrintGame(pub usize);

impl Game for PrintGame {
    type Move = i32;
    type Result = i32;
    type State = i32;
    type Error = std::io::Error; // todo

    fn metadata(&self) -> GameMetadata {
        GameMetadata {
            name: "Print Game",
            capacity: self.0,
        }
    }

    fn new() -> Self {
        Self(2)
    }

    fn apply_move(
        &mut self,
        player: PlayerId,
        mv: Self::Move,
    ) -> Result<Self::Result, Self::Error> {
        println!("Player {player:?} played move {mv}");

        Ok(mv)
    }

    fn get_state(&self) -> Self::State {
        0
    }

    fn is_over(&self) -> bool {
        false
    }
}
