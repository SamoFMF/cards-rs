use rand::prelude::SliceRandom;

use crate::card::Card;
use crate::card::common::CommonCard;
use crate::state::game::GameState;

pub trait CapturedCardsState {
    type Card: Card;

    fn get_captured_cards(&self) -> &[Self::Card];
    fn get_mut_captured_cards(&mut self) -> &mut Vec<Self::Card>;
    fn add_captured_cards(&mut self, cards: Vec<Self::Card>) {
        self.get_mut_captured_cards().extend(cards.into_iter());
    }
    fn clear_captured_cards(&mut self) {
        self.get_mut_captured_cards().clear();
    }
}

pub trait DeckState {
    type Card: Card;

    fn get_deck(&self) -> &[Self::Card];

    fn get_mut_deck(&mut self) -> &mut Vec<Self::Card>;

    fn draw_card(&mut self) -> Option<Self::Card> {
        self.get_mut_deck().pop()
    }

    fn draw_cards(&mut self, n: usize) -> Vec<Self::Card> {
        let mut cards = Vec::with_capacity(n);
        while cards.len() < n {
            match self.draw_card() {
                Some(card) => cards.push(card),
                None => break,
            }
        }

        cards
    }

    fn shuffle(&mut self) {
        DeckState::get_mut_deck(self).shuffle(&mut rand::rng());
    }

    // todo: You might consider adding add_card_to_deck(&mut self, card: Self::Card) or
    //  shuffle_deck(&mut self) methods to this trait if those are common deck operations you
    //  want to standardize. extend_deck(&mut self, cards: Vec<Self::Card>) could also be useful.
}

pub trait TrumpState: GameState {
    type Card: CommonCard;

    fn get_trump_suit(&self) -> &<Self::Card as CommonCard>::Suit;
    fn set_trump_suit(&mut self, suit: <Self::Card as CommonCard>::Suit);
    fn get_trump_card(&self) -> Option<&Self::Card>;
    fn take_trump_card(&mut self) -> Option<Self::Card>;
    fn swap_trump_card(&mut self, card: Self::Card) -> Option<Self::Card>;
    fn is_closed(&self) -> bool;
    fn update_is_closed(&mut self, is_closed: bool);
}

pub trait TrickState: GameState {
    type Card: CommonCard;

    fn get_trick_cards(&self) -> &[Self::Card];
    fn play_card(&mut self, card: Self::Card);
    fn clear_trick(&mut self) -> Vec<Self::Card>;
}

pub trait DeclaredMarriageState {
    type Suit: Copy + Eq + PartialEq;

    fn get_marriages(&self) -> &[Self::Suit];
    fn get_mut_marriages(&mut self) -> &mut Vec<Self::Suit>;
    fn add_marriage(&mut self, marriage: Self::Suit);
}

pub trait ActiveMarriageState {
    type Suit: PartialEq;

    fn get_active_marriage(&self) -> Option<&Self::Suit>;
    fn set_active_marriage(&mut self, suit: Self::Suit);
    fn reset_active_marriage(&mut self);
}

// todo: round & match state traits
