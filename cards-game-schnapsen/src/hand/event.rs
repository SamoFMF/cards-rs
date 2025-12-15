use crate::state::SchnapsenClosedStock;
use cards_game::card::common::{CommonCard, Suit};

#[derive(Debug)]
pub enum HandEvent<C: CommonCard> {
    Started {
        dealer: usize,
        leader: usize,
        trump: Suit,
        rng_seed: u64,
    },
    TrickPointsAwarded {
        player: usize,
        points: C::Score,
    },
    MarriageDeclared {
        player: usize,
        suit: C::Suit,
    },
    MarriagePointsAwarded {
        player: usize,
        suit: C::Suit,
        points: C::Score,
    },
    SwappedTrump {
        player: usize,
        trump: C,
    },
    ClosedStock {
        player: usize,
        close_state: SchnapsenClosedStock,
    },
    Over {
        winner: usize,
        points: C::Score,
    },
}
