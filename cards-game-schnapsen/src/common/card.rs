use cards_game::card::Card;
use cards_game::card::common::{CommonCard, Suit};
use cards_game::deck::Deck;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

pub type SchnapsenCardScore = u8;

#[derive(Copy, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct SchnapsenCard {
    pub suit: Suit,
    pub rank: SchnapsenValue,
}

impl SchnapsenCard {
    pub fn new(suit: Suit, rank: SchnapsenValue) -> Self {
        SchnapsenCard { suit, rank }
    }
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Copy, Clone, Debug, PartialEq)]
#[repr(u8)]
pub enum SchnapsenValue {
    Jack = 2,
    Queen = 3,
    King = 4,
    Ten = 10,
    Ace = 11,
}

impl From<SchnapsenValue> for u8 {
    fn from(value: SchnapsenValue) -> Self {
        value as u8
    }
}

impl Card for SchnapsenCard {
    type Score = SchnapsenCardScore;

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_schnapsen_card_score() {
        assert_eq!(
            11,
            SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Ace).get_score()
        );
        assert_eq!(
            10,
            SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::Ten).get_score()
        );
        assert_eq!(
            4,
            SchnapsenCard::new(Suit::Clubs, SchnapsenValue::King).get_score()
        );
        assert_eq!(
            3,
            SchnapsenCard::new(Suit::Spades, SchnapsenValue::Queen).get_score()
        );
        assert_eq!(
            2,
            SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Jack).get_score()
        );

        let total_score: u8 = <SchnapsenCard as Deck>::new()
            .into_iter()
            .map(|card| card.get_score())
            .sum();
        assert_eq!(120, total_score);
    }

    #[test]
    fn test_schnapsen_card_equality() {
        let c1 = SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Ace);
        let c2 = SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Ace);
        let c3 = SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Ten);
        let c4 = SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::Ace);

        assert_eq!(c1, c2);
        assert_ne!(c1, c3);
        assert_ne!(c1, c4);
    }
}
