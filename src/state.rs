use crate::card::Card;

/// Game State
pub trait State {
    type Card: Card;

    fn get_discard_piles(&self) -> &[Vec<Self::Card>];

    fn get_mut_discard_piles(&mut self) -> &mut [Vec<Self::Card>];

    fn get_current_player(&self) -> usize;

    fn set_current_player(&mut self, player: usize);
}

/// Game State with Player Hand
pub trait HandState: State {
    fn get_hands(&self) -> &[Vec<Self::Card>];

    fn get_mut_hands(&mut self) -> &mut [Vec<Self::Card>];

    fn get_current_player_hand(&self) -> &[Self::Card] {
        let player = self.get_current_player();
        &self.get_hands()[player]
    }

    fn get_mut_current_player_hand(&mut self) -> &mut Vec<Self::Card> {
        let player = self.get_current_player();
        &mut self.get_mut_hands()[player]
    }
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

/// Game State with Tricks
pub trait TrickState: State {
    fn get_trick_cards(&self) -> &[Self::Card];
    fn push_card(&mut self, card: Self::Card);
    fn clear_trick(&mut self);
}

pub trait RoundGameState: State {
    fn get_current_round_score(&self) -> &[i32];
    fn reset_for_new_trick(&mut self);
    fn get_cards_left_in_hands(&self) -> usize;
}
