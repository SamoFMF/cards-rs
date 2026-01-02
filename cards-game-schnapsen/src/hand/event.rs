use crate::state::SchnapsenClosedStock;
use cards_game::card::common::CommonCard;

#[derive(Debug)]
pub enum HandEvent<C: CommonCard> {
    Started {
        leader: usize,
    },
    TrumpCardSet(C),
    DeckShuffled {
        seed: u64,
    },
    CardsDealt {
        deals: Vec<(usize, Vec<C>)>,
    },
    PlayerToMove(usize),
    CardPlayed {
        player: usize,
        card: C,
    },
    TrickEnded {
        winner: usize,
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
        card: C,
    },
    ClosedStock(SchnapsenClosedStock),
    Ended {
        winner: usize,
        points: u8,
    },
}
