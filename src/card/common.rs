use crate::card::Card;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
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
