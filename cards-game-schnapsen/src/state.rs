use crate::common::card::SchnapsenCardScore;
use cards_game::card::common::CommonCard;
use cards_game::deck::Deck;
use cards_game::state::common::{
    ActiveMarriageState, CloseStockState, DeckState, TrickState, TrumpState,
};
use cards_game::state::game::GameState;
use player::SchnapsenPlayer;

pub mod player;

#[derive(Copy, Clone, Debug)]
pub struct SchnapsenClosedStock {
    pub player: usize,
    pub opponent_points: SchnapsenCardScore,
}

pub struct SchnapsenState<C: CommonCard> {
    current_player: Option<usize>,
    players: Vec<SchnapsenPlayer<C>>,
    deck: Vec<C>,
    trick: Vec<C>,
    trump_card: Option<C>,
    trump_suit: C::Suit,
    active_marriage: Option<C::Suit>,
    closed_stock: Option<SchnapsenClosedStock>,
}

impl<C: CommonCard + Deck> SchnapsenState<C> {
    pub fn new(starting_player: usize, num_players: usize) -> Self {
        let players = (0..num_players).map(|_| SchnapsenPlayer::new()).collect();

        let deck = C::new();
        let trump_suit = deck.last().unwrap().get_suit().clone();

        Self {
            current_player: Some(starting_player),
            players,
            deck,
            trick: vec![],
            trump_card: None,
            trump_suit,
            active_marriage: None,
            closed_stock: None,
        }
    }
}

impl<C: CommonCard> GameState for SchnapsenState<C> {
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

impl<C: CommonCard> DeckState for SchnapsenState<C> {
    type Card = C;

    fn get_deck(&self) -> &[Self::Card] {
        &self.deck
    }

    fn get_mut_deck(&mut self) -> &mut Vec<Self::Card> {
        &mut self.deck
    }
}

impl<C: CommonCard> TrumpState for SchnapsenState<C> {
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

impl<C: CommonCard> CloseStockState for SchnapsenState<C> {
    type Card = C;
    type ClosedStockState = SchnapsenClosedStock;

    fn get_closed_state(&self) -> Option<&Self::ClosedStockState> {
        self.closed_stock.as_ref()
    }

    fn close_stock(&mut self, state: Self::ClosedStockState) {
        self.closed_stock.replace(state);
    }
}

impl<C: CommonCard> TrickState for SchnapsenState<C> {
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
        self.clear_trick();
    }
}

impl<C: CommonCard> ActiveMarriageState for SchnapsenState<C> {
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
    use crate::common::card::{SchnapsenCard, SchnapsenValue};
    use cards_game::card::common::Suit;

    use super::*;

    // region:general
    #[test]
    fn test_new_2_players() {
        let state: SchnapsenState<SchnapsenCard> = SchnapsenState::new(0, 2);
        assert_eq!(Some(0), state.current_player);
        assert_eq!(2, state.players.len());
        assert_eq!(20, state.deck.len());
        assert!(state.trick.is_empty());
        assert!(state.trump_card.is_none()); // trump card is None, but trump suit has a value
        assert!(state.active_marriage.is_none());
        assert!(state.closed_stock.is_none());
    }
    // endregion

    // region:GameState
    #[test]
    fn test_player_setup() {
        let mut state: SchnapsenState<SchnapsenCard> = SchnapsenState::new(0, 2);
        assert_eq!(2, GameState::get_player_count(&state));
        assert_eq!(Some(0), GameState::get_current_player_idx(&state));
        assert_eq!(
            &GameState::get_players(&state)[0] as *const SchnapsenPlayer<SchnapsenCard>,
            GameState::get_current_player(&state).unwrap() as *const SchnapsenPlayer<SchnapsenCard>
        );

        GameState::set_current_player_idx(&mut state, Some(1));
        assert_eq!(Some(1), GameState::get_current_player_idx(&state));

        GameState::set_current_player_idx(&mut state, None);
        assert!(GameState::get_current_player_idx(&state).is_none());
    }
    // endregion

    // region:DeckState
    #[test]
    fn test_deck_draw_card() {
        let mut state: SchnapsenState<SchnapsenCard> = SchnapsenState::new(0, 2);
        assert_eq!(20, DeckState::get_deck(&state).len());

        let drawn_card = DeckState::draw_card(&mut state);
        assert!(drawn_card.is_some());
        assert_eq!(19, DeckState::get_deck(&state).len());
        assert!(!DeckState::get_deck(&state).contains(&drawn_card.unwrap()));
    }

    #[test]
    fn test_deck_draw_cards() {
        let mut state: SchnapsenState<SchnapsenCard> = SchnapsenState::new(0, 2);
        assert_eq!(20, DeckState::get_deck(&state).len());

        let drawn_cards = DeckState::draw_cards(&mut state, 5);
        assert_eq!(5, drawn_cards.len());
        assert_eq!(15, DeckState::get_deck(&state).len());
        for drawn_card in drawn_cards {
            assert!(!DeckState::get_deck(&state).contains(&drawn_card));
        }

        let drawn_cards = DeckState::draw_cards(&mut state, 20);
        assert_eq!(15, drawn_cards.len());
        assert!(DeckState::get_deck(&state).is_empty());
        for drawn_card in drawn_cards {
            assert!(!DeckState::get_deck(&state).contains(&drawn_card));
        }

        let drawn_card = DeckState::draw_card(&mut state);
        assert!(drawn_card.is_none());
    }
    // endregion

    // region:TrumpState
    #[test]
    fn test_trump_swap() {
        let mut state: SchnapsenState<SchnapsenCard> = SchnapsenState::new(0, 2);
        assert!(TrumpState::get_trump_card(&state).is_none());

        let new_trump = SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Queen);
        assert!(TrumpState::swap_trump_card(&mut state, new_trump).is_none());
        assert_eq!(Some(&new_trump), TrumpState::get_trump_card(&state));
        assert_eq!(new_trump.suit, *TrumpState::get_trump_suit(&state));

        let trump = TrumpState::take_trump_card(&mut state);
        assert_eq!(Some(new_trump), trump);
        assert!(TrumpState::get_trump_card(&state).is_none());
        assert_eq!(new_trump.suit, *TrumpState::get_trump_suit(&state));

        assert!(TrumpState::take_trump_card(&mut state).is_none());
        assert!(TrumpState::get_trump_card(&state).is_none());
        assert_eq!(new_trump.suit, *TrumpState::get_trump_suit(&state));
    }

    #[test]
    fn test_is_closed() {
        let mut state: SchnapsenState<SchnapsenCard> = SchnapsenState::new(0, 2);
        assert!(!CloseStockState::is_closed(&state));

        CloseStockState::close_stock(&mut state, SchnapsenClosedStock { player: 0 });
        assert!(CloseStockState::is_closed(&state));

        CloseStockState::close_stock(&mut state, SchnapsenClosedStock { player: 1 });
        assert!(CloseStockState::is_closed(&state));
    }
    // endregion

    // region:TrickState
    #[test]
    fn test_tricks() {
        let mut state: SchnapsenState<SchnapsenCard> = SchnapsenState::new(0, 2);
        assert!(TrickState::get_trick_cards(&state).is_empty());

        let cleared_trick = TrickState::clear_trick(&mut state);
        assert!(cleared_trick.is_empty());
        assert!(TrickState::get_trick_cards(&state).is_empty());

        let card1 = SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Queen);
        TrickState::play_card(&mut state, card1);
        assert_eq!(1, TrickState::get_trick_cards(&state).len());
        assert!(TrickState::get_trick_cards(&state).contains(&card1));

        let card2 = SchnapsenCard::new(Suit::Hearts, SchnapsenValue::Ace);
        TrickState::play_card(&mut state, card2);
        assert_eq!(2, TrickState::get_trick_cards(&state).len());
        assert!(TrickState::get_trick_cards(&state).contains(&card1));
        assert!(TrickState::get_trick_cards(&state).contains(&card2));

        let cleared_trick = TrickState::clear_trick(&mut state);
        assert_eq!(2, cleared_trick.len());
        assert!(TrickState::get_trick_cards(&state).is_empty());
    }
    // endregion

    // region:ActiveMarriageState
    #[test]
    fn test_active_marriage_state() {
        let mut state: SchnapsenState<SchnapsenCard> = SchnapsenState::new(0, 2);
        assert!(ActiveMarriageState::get_active_marriage(&state).is_none());

        ActiveMarriageState::reset_active_marriage(&mut state);
        assert!(ActiveMarriageState::get_active_marriage(&state).is_none());

        let suit = Suit::Hearts;
        ActiveMarriageState::set_active_marriage(&mut state, suit);
        assert_eq!(
            Some(&suit),
            ActiveMarriageState::get_active_marriage(&state)
        );

        ActiveMarriageState::reset_active_marriage(&mut state);
        assert!(ActiveMarriageState::get_active_marriage(&state).is_none());
    }
    // endregion
}
