use crate::state::SchnapsenClosedStock;
use cards_game::card::common::CommonCard;

#[derive(Debug)]
pub enum HandEvent<C: CommonCard> {
    Started {
        dealer: usize,
        leader: usize,
        trump: C,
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
    Ended {
        winner: usize,
        points: C::Score,
    },
}
