use crate::card::Card;

pub mod common;
pub mod event;
pub mod game;
pub mod player;

/// Game State
pub trait State {
    type Card: Card;

    fn get_current_player(&self) -> usize;

    fn set_current_player(&mut self, player: usize);

    fn get_discard_piles(&self) -> &[Vec<Self::Card>];

    fn get_mut_discard_piles(&mut self) -> &mut [Vec<Self::Card>];

    fn get_current_player_discard_pile(&self, player: usize) -> &[Self::Card] {
        let discard_piles = self.get_discard_piles();
        &discard_piles[player % discard_piles.len()]
    }

    fn get_mut_current_player_discard_pile(&mut self, player: usize) -> &mut [Self::Card] {
        let discard_piles = self.get_mut_discard_piles();
        &mut discard_piles[player % discard_piles.len()]
    }
}

/// RNG State
pub trait RngState {
    fn get_seed(&self) -> u64;
}

/// Hand State
pub trait HandState {
    type HandId;
    type Player;

    fn get_id(&self) -> Self::HandId;
    fn get_player(&self, player: usize) -> &Self::Player;
    fn get_mut_player(&mut self, player: usize) -> &mut Self::Player;
}

/// Game State with Card Deck
pub trait DeckState: State {
    fn get_decks(&self) -> &[Vec<Self::Card>];

    fn get_mut_decks(&mut self) -> &mut [Vec<Self::Card>];

    fn get_player_deck(&self, player: usize) -> &[Self::Card] {
        let decks = self.get_decks();
        &decks[player % decks.len()]
    }

    fn draw_card(&mut self, player: usize) -> Option<Self::Card> {
        let decks = self.get_mut_decks();
        decks[player % decks.len()].pop()
    }

    fn draw_cards(&mut self, player: usize, n: usize) -> Vec<Self::Card> {
        let mut cards = Vec::with_capacity(n);
        while cards.len() < n {
            match self.draw_card(player) {
                Some(card) => cards.push(card),
                None => break,
            }
        }

        cards
    }
}

pub trait HandGameState: State {
    fn get_current_hand_score(&self) -> &[i32];
    fn reset_for_new_trick(&mut self);
    fn get_cards_left_in_hands(&self) -> usize;
}
