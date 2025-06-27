use crate::card::common::CommonCard;
use crate::r#move::Move;

#[derive(Debug, PartialEq)]
pub enum SchnapsenMove<C: CommonCard> {
    Card(C),
    Marriage(C::Suit),
    TrumpSwap,
    CloseStock,
}

impl<C: CommonCard> Move<C> for SchnapsenMove<C> {}
