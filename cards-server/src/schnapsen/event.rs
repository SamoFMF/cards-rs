use cards_core::PlayerId;
use cards_game::card::common::CommonCard;
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "type", content = "data")]
pub enum SchnapsenClientEvent<C: CommonCard> {
    // region:flow
    PlayerToMove(PlayerId),
    // endregion

    // region:cards
    DrawCards(Vec<C>),
    CardPlayed {
        player: PlayerId,
        card: C,
    },
    // endregion

    // region:trick
    TrickStarted {
        leader: PlayerId,
    },
    TrickEnded {
        winner: PlayerId,
    },
    // endregion

    // region:hand
    HandStarted {
        leader: PlayerId,
        trump: C,
    },
    MarriageDeclared {
        player: PlayerId,
        suit: C::Suit,
    },
    MarriagePointsAwarded {
        player: PlayerId,
        suit: C::Suit,
        points: C::Score,
    },
    TrickPointsAwarded {
        player: PlayerId,
        points: C::Score,
    },
    StockClosed {
        player: PlayerId,
    },
    SwappedTrump {
        player: PlayerId,
        trump: C,
    },
    HandEnded {
        winner: PlayerId,
        points: C::Score,
    },
    // endregion

    // region:round
    RoundStarted {
        round: usize,
    },
    HandPointsAwarded {
        player: PlayerId,
        points: u8,
    },
    RoundEnded {
        winner: PlayerId,
    },
    // endregion
}
