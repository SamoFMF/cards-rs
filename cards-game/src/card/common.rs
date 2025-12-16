use crate::card::Card;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum Suit {
    Hearts,
    Diamonds,
    Spades,
    Clubs,
}

pub trait CommonCard: Card {
    type Suit: Clone + PartialEq;
    type Rank: PartialEq;

    fn get_suit(&self) -> &Self::Suit;

    fn get_rank(&self) -> &Self::Rank;
}
