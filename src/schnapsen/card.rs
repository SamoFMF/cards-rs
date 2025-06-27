use crate::card::Card;
use crate::card::common::{CommonCard, Suit};
use crate::deck::Deck;

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct SchnapsenCard {
    pub suit: Suit,
    pub rank: SchnapsenValue,
}

impl SchnapsenCard {
    pub fn new(suit: Suit, rank: SchnapsenValue) -> Self {
        SchnapsenCard { suit, rank }
    }
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum SchnapsenValue {
    Jack = 2,
    Queen = 3,
    King = 4,
    Ten = 10,
    Ace = 11,
}

impl Card for SchnapsenCard {
    type Score = u8;

    fn get_score(&self) -> Self::Score {
        self.rank as u8
    }
}

impl CommonCard for SchnapsenCard {
    type Suit = Suit;
    type Rank = SchnapsenValue;

    fn get_suit(&self) -> &Self::Suit {
        &self.suit
    }

    fn get_rank(&self) -> &Self::Rank {
        &self.rank
    }
}

impl Deck for SchnapsenCard {
    fn new() -> Vec<Self>
    where
        Self: Sized,
    {
        let suits = [Suit::Diamonds, Suit::Spades, Suit::Hearts, Suit::Clubs];
        let values = [
            SchnapsenValue::Ace,
            SchnapsenValue::Ten,
            SchnapsenValue::King,
            SchnapsenValue::Queen,
            SchnapsenValue::Jack,
        ];

        let mut deck = Vec::with_capacity(suits.len() * values.len());
        for suit in suits {
            for value in values {
                deck.push(SchnapsenCard::new(suit, value));
            }
        }

        deck
    }
}
