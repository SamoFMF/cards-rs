use crate::card::Card;
use crate::schnapsen::player::SchnapsenPlayer;
use crate::state::common::{DeckState, TrickState, TrumpState};
use crate::state::game::GameState;

pub struct SchnapsenState<C: Card> {
    current_player: Option<usize>,
    players: Vec<SchnapsenPlayer<C>>,
    deck: Vec<C>,
    trick: Vec<C>,
    trump_card: C,
    is_closed: bool,
}

impl<C: Card + Copy> SchnapsenState<C> {
    #[cfg(test)]
    pub fn new_test(
        current_player: Option<usize>,
        players: Vec<SchnapsenPlayer<C>>,
        deck: Vec<C>,
        trick: Vec<C>,
        trump_card: C,
        is_closed: bool,
    ) -> Self {
        Self {
            current_player,
            players,
            deck,
            trick,
            trump_card,
            is_closed,
        }
    }
}

impl<C: Card> GameState for SchnapsenState<C> {
    type Card = C;
    type Player = SchnapsenPlayer<C>;

    fn get_players(&self) -> &[Self::Player] {
        &self.players
    }

    fn get_mut_players(&mut self) -> &mut Vec<Self::Player> {
        &mut self.players
    }

    fn get_current_player_idx(&self) -> Option<usize> {
        self.current_player.clone()
    }

    fn set_current_player_idx(&mut self, player: Option<usize>) {
        self.current_player = player.map(|player| player % self.players.len())
    }

    fn get_current_player(&self) -> Option<&Self::Player> {
        self.get_current_player_idx().map(|idx| &self.players[idx])
    }

    fn get_mut_current_player(&mut self) -> Option<&mut Self::Player> {
        self.get_current_player_idx()
            .map(|idx| &mut self.players[idx])
    }
}

impl<C: Card> DeckState for SchnapsenState<C> {
    type Card = C;


    fn get_deck(&self) -> &[Self::Card] {
        &self.deck
    }

    fn get_mut_deck(&mut self) -> &mut Vec<Self::Card> {
        &mut self.deck
    }
}

impl<C: Card> TrumpState for SchnapsenState<C> {

    fn get_trump_card(&self) -> &Self::Card {
        &self.trump_card
    }

    fn swap_trump_card(&mut self, card: Self::Card) -> Self::Card {
        std::mem::replace(&mut self.trump_card, card)
    }

    fn is_closed(&self) -> bool {
        self.is_closed
    }

    fn update_is_closed(&mut self, is_closed: bool) {
        self.is_closed = is_closed;
    }
}

impl<C: Card> TrickState for SchnapsenState<C> {
    fn get_trick_cards(&self) -> &[Self::Card] {
        &self.trick
    }

    fn play_card(&mut self, card: Self::Card) {
        self.trick.push(card);
    }

    fn clear_trick(&mut self) -> Vec<Self::Card> {
        std::mem::take(&mut self.trick)
    }
}

// impl<C: Card> State for SchnapsenState<C> {
//     type Card = C;
//
//     fn get_discard_piles(&self) -> &[Vec<Self::Card>] {
//         // self.players.iter().map(|player| &player.tricks).collect()
//         todo!()
//     }
//
//     fn get_mut_discard_piles(&mut self) -> &mut [Vec<Self::Card>] {
//         // self.players.iter_mut().map(|player| &mut player.tricks).collect()
//         todo!()
//     }
//
//     fn get_current_player(&self) -> usize {
//         self.current_player
//     }
//
//     fn set_current_player(&mut self, player: usize) {
//         self.current_player = player;
//     }
// }
//
// impl<C: Card> HandState for SchnapsenState<C> {
//     fn get_hands(&self) -> &[Vec<Self::Card>] {
//         // self.players.iter().map(|player| &player.hand).collect()
//         todo!()
//     }
//
//     fn get_mut_hands(&mut self) -> &mut [Vec<Self::Card>] {
//         // self.players.iter_mut().map(|player| &mut player.hand).collect()
//         todo!()
//     }
// }
//
// impl<C: Card> DeckState for SchnapsenState<C> {
//     fn get_decks(&self) -> &[Vec<Self::Card>] {
//         std::slice::from_ref(&self.deck)
//     }
//
//     fn get_mut_decks(&mut self) -> &mut [Vec<Self::Card>] {
//         std::slice::from_mut(&mut self.deck)
//     }
// }
//
// impl<C: Card> TrickState for SchnapsenState<C> {
//     fn get_trick_cards(&self) -> &[Self::Card] {
//         &self.trick
//     }
//
//     fn push_card(&mut self, card: Self::Card) {
//         self.trick.push(card);
//     }
//
//     fn clear_trick(&mut self) {
//         self.trick.clear();
//     }
// }
