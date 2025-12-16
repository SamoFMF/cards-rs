use cards_game::card::common::CommonCard;
use cards_game::r#move::Move;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[derive(Copy, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "type", content = "data"))]
pub enum SchnapsenMove<C: CommonCard> {
    Card(C),
    Marriage(C::Suit),
    TrumpSwap,
    CloseStock,
}

impl<C: CommonCard> Move<C> for SchnapsenMove<C> {}
