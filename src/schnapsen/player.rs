use crate::card::Card;
use crate::card::common::Suit;
use crate::state::common::{CapturedCardsState, DeclaredMarriageState};
use crate::state::player::PlayerState;

#[derive(Clone)]
pub struct SchnapsenPlayer<C: Card> {
    pub hand: Vec<C>,
    pub tricks: Vec<C>,
    pub marriages: Vec<Suit>,
}

impl<C: Card> SchnapsenPlayer<C> {
    pub fn new() -> Self {
        Self {
            hand: vec![],
            tricks: vec![],
            marriages: vec![],
        }
    }

    #[cfg(test)]
    pub fn new_test(hand: Vec<C>, tricks: Vec<C>, marriages: Vec<Suit>) -> Self {
        Self {
            hand,
            tricks,
            marriages,
        }
    }
}

impl<C: Card> Default for SchnapsenPlayer<C> {
    fn default() -> Self {
        SchnapsenPlayer {
            hand: vec![],
            tricks: vec![],
            marriages: vec![],
        }
    }
}

impl<C: Card> PlayerState for SchnapsenPlayer<C> {
    type Card = C;

    fn get_hand(&self) -> &[Self::Card] {
        &self.hand
    }

    fn get_mut_hand(&mut self) -> &mut Vec<Self::Card> {
        &mut self.hand
    }
}

impl<C: Card> CapturedCardsState for SchnapsenPlayer<C> {
    type Card = C;

    fn get_captured_cards(&self) -> &[Self::Card] {
        &self.tricks
    }

    fn get_mut_captured_cards(&mut self) -> &mut Vec<Self::Card> {
        &mut self.tricks
    }
}

impl<C: Card> DeclaredMarriageState for SchnapsenPlayer<C> {
    type Suit = Suit;


    fn get_marriages(&self) -> &[Self::Suit] {
        &self.marriages
    }

    fn get_mut_marriages(&mut self) -> &mut Vec<Self::Suit> {
        &mut self.marriages
    }

    fn add_marriage(&mut self, marriage: Self::Suit) {
        self.marriages.push(marriage)
    }
}
