use crate::common::event::GameEvent;
use cards_game::card::common::CommonCard;
use std::fmt::Debug;

#[derive(Debug)]
pub struct SchnapsenResult<C, O>
where
    C: CommonCard,
    C::Score: Debug,
    C::Suit: Debug,
{
    pub outcome: O,
    pub events: Vec<GameEvent<C>>,
}
