use crate::hand::event::HandEvent;
use crate::round::event::RoundEvent;
use cards_game::card::common::CommonCard;
use std::fmt::Debug;

#[derive(Debug)]
pub enum GameEvent<C>
where
    C: CommonCard,
    C::Score: Debug,
    C::Suit: Debug,
{
    Hand(HandEvent<C>),
    Round(RoundEvent),

    // region:flow
    PlayerToMove(usize),
    CardsDealt { deals: Vec<(usize, Vec<C>)> },
    // endregion

    // region:engine
    DeckShuffled { seed: u64 },
    // endregion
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
