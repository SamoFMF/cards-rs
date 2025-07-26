use crate::card::common::CommonCard;
#[cfg(test)]
use crate::card::common::Suit;
use crate::deck::Deck;
use crate::schnapsen::player::SchnapsenPlayer;
use crate::state::common::{ActiveMarriageState, DeckState, TrickState, TrumpState};
use crate::state::game::GameState;

pub struct SchnapsenState<C: CommonCard> {
    current_player: Option<usize>,
    players: Vec<SchnapsenPlayer<C>>,
    deck: Vec<C>,
    trick: Vec<C>,
    trump_card: Option<C>,
    trump_suit: C::Suit,
    active_marriage: Option<C::Suit>,
    is_closed: bool,
}

impl<C: CommonCard + Deck> SchnapsenState<C> {
    pub fn new(starting_player: usize, num_players: usize) -> Self {
        let players = (0..num_players)
            .into_iter()
            .map(|_| SchnapsenPlayer::new())
            .collect();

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
            is_closed: false,
        }
    }

    #[cfg(test)]
    pub fn new_test(
        current_player: Option<usize>,
        players: Vec<SchnapsenPlayer<C>>,
        deck: Vec<C>,
        trick: Vec<C>,
        trump_card: C,
        active_marriage: Option<Suit>,
        is_closed: bool,
    ) -> Self {
        let trump_suit = trump_card.get_suit().clone();
        Self {
            current_player,
            players,
            deck,
            trick,
            trump_card,
            trump_suit,
            active_marriage,
            is_closed,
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

    fn set_trump_suit(&mut self, suit: <Self::Card as CommonCard>::Suit) {
        self.trump_suit = suit;
    }

    fn get_trump_card(&self) -> Option<&Self::Card> {
        self.trump_card.as_ref()
    }

    fn take_trump_card(&mut self) -> Option<Self::Card> {
        self.trump_card.take()
    }

    fn swap_trump_card(&mut self, card: Self::Card) -> Option<Self::Card> {
        self.trump_card.replace(card)
    }

    fn is_closed(&self) -> bool {
        self.is_closed
    }

    fn update_is_closed(&mut self, is_closed: bool) {
        self.is_closed = is_closed;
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
