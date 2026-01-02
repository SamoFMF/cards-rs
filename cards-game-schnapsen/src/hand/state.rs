use crate::hand::HandId;
use crate::hand::event::HandEvent;
use crate::state::SchnapsenClosedStock;
use crate::state::player::SchnapsenPlayer;
use cards_game::card::common::{CommonCard, Suit};
use cards_game::deck::Deck;
use cards_game::state::HandState;
use cards_game::state::common::{
    ActiveMarriageState, CapturedCardsState, CloseStockState, DeckState, DeclaredMarriageState,
    TrickState, TrumpState,
};
use cards_game::state::event::ApplyEvent;
use cards_game::state::game::GameState;
use cards_game::state::player::PlayerState;
use rand::SeedableRng;
use rand::prelude::StdRng;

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

impl<C> ApplyEvent<HandEvent<C>> for SchnapsenHandState<C>
where
    C: CommonCard<Suit = Suit> + Copy,
{
    fn apply_event(&mut self, event: &HandEvent<C>) {
        match event {
            HandEvent::Started { leader } => {
                self.set_current_player_idx(Some(*leader));
            }
            HandEvent::TrumpCardSet(trump_card) => {
                self.draw_card().unwrap();
                self.swap_trump_card(*trump_card);
            }
            HandEvent::DeckShuffled { seed } => {
                let mut rng = StdRng::seed_from_u64(*seed);
                self.shuffle(&mut rng);
            }
            HandEvent::CardsDealt { deals } => {
                for (player, cards) in deals {
                    let remaining_cards = self.get_deck().len();
                    let cnt = if remaining_cards < cards.len() {
                        self.take_trump_card();
                        remaining_cards
                    } else {
                        cards.len()
                    };

                    self.draw_cards(cnt);
                    self.get_mut_players()[*player]
                        .add_cards_to_hand(cards.iter().copied().collect());
                }
            }
            HandEvent::PlayerToMove(player) => {
                self.set_current_player_idx(Some(*player));
            }
            HandEvent::CardPlayed { player, card } => {
                self.get_mut_players()[*player].remove_card(card);
                self.play_card(*card);
            }
            HandEvent::TrickEnded { winner, points } => {
                let trick = self.clear_trick();

                let player = &mut self.get_mut_players()[*winner];
                player.add_points(*points);
                player.add_captured_cards(trick);
            }
            HandEvent::MarriageDeclared { player, suit } => {
                self.set_active_marriage(*suit);
                self.get_mut_players()[*player].add_marriage(*suit);
            }
            HandEvent::ResetActiveMarriage => {
                self.reset_active_marriage();
            }
            HandEvent::MarriagePointsAwarded { player, points, .. } => {
                self.get_mut_players()[*player].add_points(*points);
            }
            HandEvent::SwappedTrump { player, card } => {
                let card = self.get_mut_players()[*player].remove_card(card).unwrap();
                let trump = self.swap_trump_card(card).unwrap();
                self.get_mut_players()[*player].add_card_to_hand(trump);
            }
            HandEvent::ClosedStock(close_state) => {
                self.close_stock(*close_state);
            }
            HandEvent::Ended { .. } => {
                self.set_current_player_idx(None);
            }
        }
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

    mod apply_event {
        use super::*;
        use crate::common::card::{SchnapsenCard, SchnapsenValue};

        #[test]
        fn test_started() {
            let mut state: SchnapsenHandState<SchnapsenCard> = SchnapsenHandState::new(123, 2);
            assert!(state.current_player.is_none());

            let leader = 1;
            let event = HandEvent::Started { leader };
            state.apply_event(&event);
            assert_eq!(Some(leader), state.current_player);
        }

        #[test]
        fn test_trump_card_set() {
            let mut state: SchnapsenHandState<SchnapsenCard> = SchnapsenHandState::new(123, 2);
            assert!(state.trump_card.is_none());

            let trump_card = SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Queen);
            let event = HandEvent::TrumpCardSet(trump_card);
            state.apply_event(&event);
            assert_eq!(Some(trump_card), state.trump_card);
            assert_eq!(trump_card.suit, state.trump_suit);
        }

        #[test]
        fn test_deck_shuffled() {
            let mut state: SchnapsenHandState<SchnapsenCard> = SchnapsenHandState::new(123, 2);

            let default_deck = <SchnapsenCard as Deck>::new();
            assert_eq!(default_deck, state.deck);

            let event = HandEvent::DeckShuffled { seed: 123 };
            state.apply_event(&event);
            assert_ne!(default_deck, state.deck);
        }

        #[test]
        fn test_cards_dealt() {
            let mut state: SchnapsenHandState<SchnapsenCard> = SchnapsenHandState::new(123, 2);
            state.draw_cards(15);
            let card = state.draw_card().unwrap();
            state.swap_trump_card(card);
            assert_eq!(4, state.deck.len());

            for player in &state.players {
                assert!(player.hand.is_empty());
            }

            let event = HandEvent::CardsDealt {
                deals: vec![
                    (
                        0,
                        vec![SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Queen)],
                    ),
                    (
                        1,
                        vec![
                            SchnapsenCard::new(Suit::Clubs, SchnapsenValue::King),
                            SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::King),
                        ],
                    ),
                    (
                        0,
                        vec![
                            SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Queen),
                            SchnapsenCard::new(Suit::Spades, SchnapsenValue::Ace),
                        ],
                    ),
                ],
            };
            state.apply_event(&event);

            assert!(state.deck.is_empty());
            assert!(state.trump_card.is_none());
            assert_eq!(3, state.players[0].hand.len());
            assert_eq!(2, state.players[1].hand.len());
        }

        #[test]
        fn test_player_to_move() {
            let mut state: SchnapsenHandState<SchnapsenCard> = SchnapsenHandState::new(123, 2);
            assert!(state.current_player.is_none());

            let event = HandEvent::PlayerToMove(0);
            state.apply_event(&event);
            assert_eq!(Some(0), state.current_player);
        }

        #[test]
        fn test_card_played() {
            let mut state: SchnapsenHandState<SchnapsenCard> = SchnapsenHandState::new(123, 2);

            let player = 0;
            let card = SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Queen);
            state.players[player].hand.push(card);
            assert!(state.trick.is_empty());

            let event = HandEvent::CardPlayed { player, card };
            state.apply_event(&event);
            assert!(state.players[0].hand.is_empty());
            assert!(state.trick.contains(&card));
        }

        #[test]
        fn test_trick_ended() {
            let mut state: SchnapsenHandState<SchnapsenCard> = SchnapsenHandState::new(123, 2);

            let player = 0;
            let card = SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Queen);
            state.trick.push(card);
            assert_eq!(1, state.trick.len());
            assert!(state.players[player].hand.is_empty());
            assert_eq!(0, state.players[player].points);

            let event = HandEvent::TrickEnded {
                winner: player,
                points: 42,
            };
            state.apply_event(&event);
            assert!(state.trick.is_empty());
            assert!(state.players[player].tricks.contains(&card));
            assert_eq!(42, state.players[player].points);
        }

        #[test]
        fn test_marriage_declared() {
            let mut state: SchnapsenHandState<SchnapsenCard> = SchnapsenHandState::new(123, 2);

            let player = 0;
            assert!(state.active_marriage.is_none());
            assert!(state.players[player].marriages.is_empty());

            let suit = Suit::Clubs;
            let event = HandEvent::MarriageDeclared { player, suit };
            state.apply_event(&event);
            assert_eq!(Some(suit), state.active_marriage);
            assert!(state.players[player].marriages.contains(&suit));
        }

        #[test]
        fn test_reset_active_marriage() {
            let mut state: SchnapsenHandState<SchnapsenCard> = SchnapsenHandState::new(123, 2);
            state.active_marriage = Some(Suit::Clubs);

            let event = HandEvent::ResetActiveMarriage;
            state.apply_event(&event);
            assert!(state.active_marriage.is_none());
        }

        #[test]
        fn test_marriage_points_awarded() {
            let mut state: SchnapsenHandState<SchnapsenCard> = SchnapsenHandState::new(123, 2);

            let player = 0;
            assert_eq!(0, state.players[player].points);

            let points = 20;
            let event = HandEvent::MarriagePointsAwarded {
                player,
                points,
                suit: Suit::Clubs,
            };
            state.apply_event(&event);
            assert_eq!(points, state.players[player].points);
        }

        #[test]
        fn test_swapped_trump() {
            let mut state: SchnapsenHandState<SchnapsenCard> = SchnapsenHandState::new(123, 2);

            let player = 0;
            let trump = SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::Ace);
            let card = SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::Jack);
            state.swap_trump_card(trump);
            state.players[player].hand.push(card);

            let event = HandEvent::SwappedTrump { player, card };
            state.apply_event(&event);
            assert_eq!(Some(card), state.trump_card);
            assert_eq!(card.suit, state.trump_card.unwrap().suit);
            assert!(state.players[player].hand.contains(&trump));
            assert!(!state.players[player].hand.contains(&card));
        }

        #[test]
        fn test_closed_stock() {
            let mut state: SchnapsenHandState<SchnapsenCard> = SchnapsenHandState::new(123, 2);
            assert!(state.closed_stock.is_none());

            let closed_state = SchnapsenClosedStock {
                player: 0,
                opponent_points: 42,
            };
            let event = HandEvent::ClosedStock(closed_state);
            state.apply_event(&event);
            assert_eq!(Some(closed_state), state.closed_stock);
        }

        #[test]
        fn test_ended() {
            let mut state: SchnapsenHandState<SchnapsenCard> = SchnapsenHandState::new(123, 2);
            state.current_player = Some(0);

            let event = HandEvent::Ended {
                winner: 0,
                points: 42,
            };
            state.apply_event(&event);
            assert!(state.current_player.is_none());
        }
    }
}
