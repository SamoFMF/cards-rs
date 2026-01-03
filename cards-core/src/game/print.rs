use crate::PlayerId;
use crate::audience::{Audience, TargetedEvent};
use crate::game::{Game, GameMetadata};

#[derive(Copy, Clone, Debug)]
pub struct PrintGame(pub usize);

impl Game for PrintGame {
    type Move = i32;
    type Event = i32;
    type State = i32;
    type Error = std::io::Error; // todo

    fn metadata(&self) -> GameMetadata {
        GameMetadata {
            name: "Print Game",
            capacity: self.0,
        }
    }

    fn new() -> Self {
        Self(0)
    }

    fn start(
        &mut self,
        players: Vec<PlayerId>,
    ) -> Result<Vec<TargetedEvent<Self::Event>>, Self::Error> {
        self.0 = players.len();
        println!("Game started");
        Ok(vec![])
    }

    fn apply_move(
        &mut self,
        player: PlayerId,
        mv: Self::Move,
    ) -> Result<Vec<TargetedEvent<Self::Event>>, Self::Error> {
        println!("Player {player:?} played move {mv}");
        Ok(vec![TargetedEvent {
            audience: Audience::Everyone,
            event: mv,
        }])
    }

    fn get_state(&self) -> Self::State {
        0
    }

    fn is_over(&self) -> bool {
        false
    }
}
