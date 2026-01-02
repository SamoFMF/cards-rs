use crate::hand::HandId;
use crate::state::SchnapsenClosedStock;
use crate::state::player::SchnapsenPlayer;
use cards_game::card::common::CommonCard;
use cards_game::deck::Deck;
use cards_game::state::HandState;
use cards_game::state::common::{
    ActiveMarriageState, CloseStockState, DeckState, TrickState, TrumpState,
};
use cards_game::state::game::GameState;

pub struct SchnapsenHandState<C: CommonCard> {
    id: HandId,
    players: Vec<SchnapsenPlayer<C>>,
    current_player: Option<usize>,
    deck: Vec<C>,
    trump_card: Option<C>,
    trump_suit: C::Suit,
    active_marriage: Option<C::Suit>,
    closed_stock: Option<SchnapsenClosedStock>,
    trick: Vec<C>,
}

impl<C: CommonCard + Deck> SchnapsenHandState<C> {
    pub fn new(id: HandId, num_players: usize) -> Self {
        let players = (0..num_players).map(|_| SchnapsenPlayer::new()).collect();

        let deck = C::new();
        let trump_suit = deck.last().unwrap().get_suit().clone();
        let trick = Vec::new();

        Self {
            id,
            current_player: None,
            players,
            deck,
            trump_card: None,
            trump_suit,
            active_marriage: None,
            closed_stock: None,
            trick,
        }
    }
}

impl<C: CommonCard> GameState for SchnapsenHandState<C> {
    type Player = SchnapsenPlayer<C>;

    fn get_player_count(&self) -> usize {
        self.players.len()
    }

    fn get_players(&self) -> &[Self::Player] {
        &self.players
    }

    fn get_mut_players(&mut self) -> &mut Vec<Self::Player> {
        &mut self.players
    }

    fn get_current_player_idx(&self) -> Option<usize> {
        self.current_player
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

impl<C: CommonCard> HandState for SchnapsenHandState<C> {
    type HandId = HandId;
    type Player = SchnapsenPlayer<C>;

    fn get_id(&self) -> Self::HandId {
        self.id
    }

    fn get_player(&self, player: usize) -> &Self::Player {
        &self.players[player]
    }

    fn get_mut_player(&mut self, player: usize) -> &mut Self::Player {
        &mut self.players[player]
    }
}

impl<C: CommonCard> TrickState for SchnapsenHandState<C> {
    type Card = C;

    fn get_trick_cards(&self) -> &[Self::Card] {
        &self.trick
    }

    fn play_card(&mut self, card: Self::Card) {
        self.trick.push(card);
    }

    fn clear_trick(&mut self) -> Vec<Self::Card> {
        std::mem::take(&mut self.trick)
    }

    fn reset(&mut self) {
        unimplemented!("SchnapsenTrickState::reset");
    }
}

impl<C: CommonCard> DeckState for SchnapsenHandState<C> {
    type Card = C;

    fn get_deck(&self) -> &[Self::Card] {
        &self.deck
    }

    fn get_mut_deck(&mut self) -> &mut Vec<Self::Card> {
        &mut self.deck
    }
}

impl<C: CommonCard> TrumpState for SchnapsenHandState<C> {
    type Card = C;

    fn get_trump_suit(&self) -> &<Self::Card as CommonCard>::Suit {
        &self.trump_suit
    }

    fn get_trump_card(&self) -> Option<&Self::Card> {
        self.trump_card.as_ref()
    }

    fn take_trump_card(&mut self) -> Option<Self::Card> {
        self.trump_card.take()
    }

    fn swap_trump_card(&mut self, card: Self::Card) -> Option<Self::Card> {
        self.trump_suit = card.get_suit().clone();
        self.trump_card.replace(card)
    }
}

impl<C: CommonCard> CloseStockState for SchnapsenHandState<C> {
    type Card = C;
    type ClosedStockState = SchnapsenClosedStock;

    fn get_closed_state(&self) -> Option<&Self::ClosedStockState> {
        self.closed_stock.as_ref()
    }

    fn close_stock(&mut self, state: Self::ClosedStockState) {
        self.closed_stock.replace(state);
    }
}

impl<C: CommonCard> ActiveMarriageState for SchnapsenHandState<C> {
    type Suit = C::Suit;

    fn get_active_marriage(&self) -> Option<&Self::Suit> {
        self.active_marriage.as_ref()
    }

    fn set_active_marriage(&mut self, suit: Self::Suit) {
        self.active_marriage = Some(suit);
    }

    fn reset_active_marriage(&mut self) {
        self.active_marriage = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod general {
        use super::*;
        use crate::common::card::SchnapsenCard;

        #[test]
        fn test_new_2_players() {
            let id = 123;
            let num_players = 2;

            let state: SchnapsenHandState<SchnapsenCard> = SchnapsenHandState::new(id, num_players);
            assert_eq!(id, state.id);
            assert_eq!(num_players, state.players.len());
            assert!(state.current_player.is_none());
            assert_eq!(20, state.deck.len());
            assert!(state.trump_card.is_none());
            assert!(state.active_marriage.is_none());
            assert!(state.closed_stock.is_none());
            assert!(state.trick.is_empty());
        }
    }

    mod game_state {
        use super::*;
        use crate::common::card::SchnapsenCard;

        #[test]
        fn test_player_setup() {
            let id = 123;
            let num_players = 2;

            let mut state: SchnapsenHandState<SchnapsenCard> =
                SchnapsenHandState::new(id, num_players);
            assert_eq!(num_players, state.get_player_count());
            assert!(state.get_current_player_idx().is_none());

            state.set_current_player_idx(Some(0));
            assert_eq!(Some(0), state.get_current_player_idx());
            assert_eq!(
                &GameState::get_players(&state)[0] as *const SchnapsenPlayer<SchnapsenCard>,
                GameState::get_current_player(&state).unwrap()
                    as *const SchnapsenPlayer<SchnapsenCard>
            );
        }
    }

    mod deck_state {
        use super::*;
        use crate::common::card::SchnapsenCard;

        #[test]
        fn test_draw_card() {
            let id = 123;
            let num_players = 2;

            let mut state: SchnapsenHandState<SchnapsenCard> =
                SchnapsenHandState::new(id, num_players);
            assert_eq!(20, state.get_deck().len());

            for i in 0..20 {
                let card = state.draw_card();
                assert!(card.is_some());

                let deck = state.get_deck();
                assert_eq!(20 - i - 1, deck.len());
                assert!(!deck.contains(&card.unwrap()));
            }

            let card = state.draw_card();
            assert!(card.is_none());
            assert!(state.get_deck().is_empty());
        }

        #[test]
        fn test_draw_cards() {
            let id = 123;
            let num_players = 2;

            let mut state: SchnapsenHandState<SchnapsenCard> =
                SchnapsenHandState::new(id, num_players);
            assert_eq!(20, state.get_deck().len());

            let cards = state.draw_cards(5);
            assert_eq!(5, cards.len());

            let deck = state.get_deck();
            assert_eq!(15, deck.len());
            for card in cards {
                assert!(!deck.contains(&card));
            }

            let cards = state.draw_cards(20);
            assert_eq!(15, cards.len());
            assert!(state.get_deck().is_empty());

            let cards = state.draw_cards(5);
            assert!(cards.is_empty());
        }
    }

    mod trump_state {
        use super::*;
        use crate::common::card::{SchnapsenCard, SchnapsenValue};
        use cards_game::card::common::Suit;

        #[test]
        fn test_swap_trump() {
            let id = 123;
            let num_players = 2;

            let mut state: SchnapsenHandState<SchnapsenCard> =
                SchnapsenHandState::new(id, num_players);
            assert!(state.get_trump_card().is_none());

            let trump_card = SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Queen);
            assert!(state.swap_trump_card(trump_card).is_none());
            assert_eq!(Some(&trump_card), state.get_trump_card());
            assert_eq!(&trump_card.suit, state.get_trump_suit());

            let trump_card_new = SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::Queen);
            assert_eq!(Some(trump_card), state.swap_trump_card(trump_card_new));
            assert_eq!(Some(&trump_card_new), state.get_trump_card());
            assert_eq!(&trump_card_new.suit, state.get_trump_suit());

            let trump = state.take_trump_card();
            assert_eq!(Some(trump_card_new), trump);
            assert!(state.get_trump_card().is_none());
            assert_eq!(&trump_card_new.suit, state.get_trump_suit());
        }
    }

    mod close_stock_state {
        use super::*;
        use crate::common::card::SchnapsenCard;

        #[test]
        fn test_is_closed() {
            let id = 123;
            let num_players = 2;

            let mut state: SchnapsenHandState<SchnapsenCard> =
                SchnapsenHandState::new(id, num_players);
            assert!(!state.is_closed());

            let closed_state = SchnapsenClosedStock {
                player: 0,
                opponent_points: 42,
            };
            state.close_stock(closed_state);
            assert!(state.is_closed());
            assert_eq!(Some(&closed_state), state.get_closed_state());
        }
    }

    mod trick_state {
        use super::*;
        use crate::common::card::{SchnapsenCard, SchnapsenValue};
        use cards_game::card::common::Suit;

        #[test]
        fn test_tricks() {
            let id = 123;
            let num_players = 2;

            let mut state: SchnapsenHandState<SchnapsenCard> =
                SchnapsenHandState::new(id, num_players);
            assert!(state.get_trick_cards().is_empty());
            assert!(state.clear_trick().is_empty());

            let card1 = SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Queen);
            state.play_card(card1);

            let trick = state.get_trick_cards();
            assert_eq!(1, trick.len());
            assert!(trick.contains(&card1));

            let card2 = SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Ace);
            state.play_card(card2);

            let trick = state.get_trick_cards();
            assert_eq!(2, trick.len());
            assert!(trick.contains(&card1));
            assert!(trick.contains(&card2));

            let cleared_trick = state.clear_trick();
            assert!(state.get_trick_cards().is_empty());
            assert_eq!(2, cleared_trick.len());
            assert!(cleared_trick.contains(&card1));
            assert!(cleared_trick.contains(&card2));
        }
    }

    mod active_marriage_state {
        use super::*;
        use crate::common::card::SchnapsenCard;
        use cards_game::card::common::Suit;

        #[test]
        fn test_state() {
            let id = 123;
            let num_players = 2;

            let mut state: SchnapsenHandState<SchnapsenCard> =
                SchnapsenHandState::new(id, num_players);
            assert!(state.get_active_marriage().is_none());

            state.reset_active_marriage();
            assert!(state.get_active_marriage().is_none());

            let marriage = Suit::Clubs;
            state.set_active_marriage(marriage);
            assert_eq!(Some(&marriage), state.get_active_marriage());

            state.reset_active_marriage();
            assert!(state.get_active_marriage().is_none());
        }
    }
}
