use crate::common::card::SchnapsenCard;
use crate::common::event::GameEvent;
use crate::common::r#move::SchnapsenMove;
use crate::round::context::RoundContext;
use crate::round::rules::SchnapsenRoundRules;
use crate::round::state::SchnapsenRoundState;
use cards_game::engine::GameEngine;
use cards_game::rules::GameRules;
use rand::RngCore;

pub struct SchnapsenEngine {
    state: SchnapsenRoundState<SchnapsenCard, 2>,
}

impl GameEngine for SchnapsenEngine {
    type Card = SchnapsenCard;
    type Move = SchnapsenMove<SchnapsenCard>;
    type Event = GameEvent<SchnapsenCard>;
    type Snapshot = ();

    fn create() -> Self {
        Self {
            state: SchnapsenRoundState::new(rand::rng().next_u64()),
        }
    }

    fn start(&mut self) -> Vec<Self::Event> {
        let ctx = RoundContext { id: 0 };
        SchnapsenRoundRules::start(&mut self.state, ctx).events
    }

    fn apply_move(&mut self, player: usize, mv: Self::Move) -> Vec<Self::Event> {
        SchnapsenRoundRules::play_move(&mut self.state, player, mv)
            .map(|res| res.events)
            .unwrap_or_default()
    }

    fn get_snapshot(&self) -> Self::Snapshot {
        ()
    }

    fn is_over(&self) -> bool {
        SchnapsenRoundRules::is_game_over(&self.state)
    }
}
