use crate::hand::event::HandEvent;
use crate::round::event::RoundEvent;
use crate::trick::event::TrickEvent;
use cards_game::card::common::CommonCard;
use std::fmt::Debug;

#[derive(Debug)]
pub enum GameEvent<C>
where
    C: CommonCard,
    C::Score: Debug,
    C::Suit: Debug,
{
    Trick(TrickEvent<C>),
    Hand(HandEvent<C>),
    Round(RoundEvent),

    // region:flow
    PlayerToMove(usize),
    CardDealt { player: usize, card: C },
    CardsDealt { deals: Vec<(usize, Vec<C>)> },
    // endregion

    // region:engine
    DeckShuffled { seed: u64 },
    // endregion
}

impl<C> From<TrickEvent<C>> for GameEvent<C>
where
    C: CommonCard,
    C::Score: Debug,
    C::Suit: Debug,
{
    fn from(event: TrickEvent<C>) -> Self {
        Self::Trick(event)
    }
}

impl<C> From<HandEvent<C>> for GameEvent<C>
where
    C: CommonCard,
    C::Score: Debug,
    C::Suit: Debug,
{
    fn from(event: HandEvent<C>) -> Self {
        Self::Hand(event)
    }
}

impl<C> From<RoundEvent> for GameEvent<C>
where
    C: CommonCard,
    C::Score: Debug,
    C::Suit: Debug,
{
    fn from(event: RoundEvent) -> Self {
        Self::Round(event)
    }
}
