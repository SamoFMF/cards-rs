use crate::common::card::SchnapsenCard;
use crate::common::event::GameEvent;
use crate::common::r#move::SchnapsenMove;
use crate::hand::context::HandContext;
use crate::hand::rules::SchnapsenHandRules;
use crate::state::SchnapsenState;
use cards_game::engine::GameEngine;
use cards_game::rules::GameRules;
use cards_game::state::game::GameState;
use rand::RngCore;

pub struct SchnapsenEngine {
    state: SchnapsenState<SchnapsenCard>,
    dealer: usize,
}

impl GameEngine for SchnapsenEngine {
    type Card = SchnapsenCard;
    type Move = SchnapsenMove<SchnapsenCard>;
    type Event = GameEvent<SchnapsenCard>;
    type Snapshot = ();

    fn create() -> Self {
        Self {
            state: SchnapsenState::new(0, 2),
            dealer: 0,
        }
    }

    fn start(&mut self) -> Vec<Self::Event> {
        let ctx = HandContext {
            dealer: self.dealer,
            rng_seed: rand::rng().next_u64(),
        };

        self.dealer += 1;
        self.dealer %= self.state.get_player_count();

        SchnapsenHandRules::start(&mut self.state, ctx).events
    }

    fn apply_move(&mut self, player: usize, mv: Self::Move) -> Vec<Self::Event> {
        SchnapsenHandRules::play_move(&mut self.state, player, mv)
            .map(|res| res.events)
            .unwrap_or_default()
    }

    fn get_snapshot(&self) -> Self::Snapshot {
        ()
    }

    fn is_over(&self) -> bool {
        SchnapsenHandRules::is_game_over(&self.state)
    }
}
