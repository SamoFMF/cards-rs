use crate::state::SchnapsenClosedStock;
use cards_game::card::common::CommonCard;

#[derive(Debug)]
pub enum HandEvent<C: CommonCard> {
    Started {
        leader: usize,
    },
    TrumpCardSet(C),
    CardPlayed {
        player: usize,
        card: C,
    },
    TrickEnded {
        winner: usize,
        points: C::Score,
    },
    TrickPointsAwarded {
        player: usize,
        points: C::Score,
    },
    MarriageDeclared {
        player: usize,
        suit: C::Suit,
    },
    ResetActiveMarriage,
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
        points: u8,
    },
}
