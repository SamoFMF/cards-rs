use crate::card::Card;
use crate::card::common::CommonCard;
use crate::state::game::GameState;
use rand::Rng;
use rand::prelude::SliceRandom;

pub trait CapturedCardsState {
    type Card: Card;

    fn get_captured_cards(&self) -> &[Self::Card];
    fn get_mut_captured_cards(&mut self) -> &mut Vec<Self::Card>;
    fn add_captured_cards(&mut self, cards: Vec<Self::Card>) {
        self.get_mut_captured_cards().extend(cards);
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

    fn shuffle<R: Rng>(&mut self, rng: &mut R) {
        DeckState::get_mut_deck(self).shuffle(rng);
    }
}

pub trait TrumpState: GameState {
    type Card: CommonCard;

    fn get_trump_suit(&self) -> &<Self::Card as CommonCard>::Suit;
    fn get_trump_card(&self) -> Option<&Self::Card>;
    fn take_trump_card(&mut self) -> Option<Self::Card>;
    fn swap_trump_card(&mut self, card: Self::Card) -> Option<Self::Card>;
}

pub trait CloseStockState: GameState {
    type Card: CommonCard;
    type ClosedStockState;

    fn is_closed(&self) -> bool {
        CloseStockState::get_closed_state(self).is_some()
    }
    fn get_closed_state(&self) -> Option<&Self::ClosedStockState>;
    fn close_stock(&mut self, state: Self::ClosedStockState);
}

pub trait TrickState {
    type Card: CommonCard;

    fn get_trick_cards(&self) -> &[Self::Card];
    fn play_card(&mut self, card: Self::Card);
    fn clear_trick(&mut self) -> Vec<Self::Card>;
    fn reset(&mut self);
}

pub trait PointsState {
    type Points;

    fn get_points(&self, player: usize) -> Self::Points;
    fn add_points(&mut self, player: usize, points: Self::Points);
    fn set_points(&mut self, player: usize, points: Self::Points);
}

pub trait RoundState {
    type Hand;
    type HandId;

    fn get_dealer(&self) -> usize;
    fn set_dealer(&mut self, dealer: usize);
    fn new_hand(&mut self) -> Self::HandId;
    fn get_hand(&self) -> &Self::Hand;
    fn get_mut_hand(&mut self) -> &mut Self::Hand;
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

// todo: hand & match state traits
