use cards_game::card::common::{CommonCard, Suit};
use cards_game::state::common::{
    ActiveMarriageState, CloseStockState, DeckState, TrickState, TrumpState,
};
use cards_game::state::game::GameState;
use cards_game::state::player::PlayerState;
use cards_game_schnapsen::common::card::{SchnapsenCard, SchnapsenValue};
use cards_game_schnapsen::hand::state::SchnapsenHandState;
use cards_game_schnapsen::state::SchnapsenClosedStock;

pub enum SetTrump<C: CommonCard> {
    Card(C),
    Suit(C::Suit),
}

pub struct GameStateOptions {
    pub starting_player: usize,
    pub num_players: usize,
    pub deck: Option<Vec<SchnapsenCard>>,
    pub trick: Option<Vec<SchnapsenCard>>,
    pub trump: Option<SetTrump<SchnapsenCard>>,
    pub active_marriage: Option<Suit>,
    pub closed_stock: Option<SchnapsenClosedStock>,
}

impl GameStateOptions {
    pub fn new(starting_player: usize, num_players: usize) -> Self {
        Self {
            starting_player,
            num_players,
            deck: None,
            trick: None,
            trump: None,
            active_marriage: None,
            closed_stock: None,
        }
    }

    pub fn with_deck(mut self, deck: Vec<SchnapsenCard>) -> Self {
        self.deck = Some(deck);
        self
    }

    pub fn with_trick(mut self, trick: Vec<SchnapsenCard>) -> Self {
        self.trick = Some(trick);
        self
    }

    pub fn with_trump(mut self, trump: SetTrump<SchnapsenCard>) -> Self {
        self.trump = Some(trump);
        self
    }

    pub fn with_active_marriage(mut self, active_marriage: Suit) -> Self {
        self.active_marriage = Some(active_marriage);
        self
    }

    pub fn with_closed_stock(mut self, closed_stock: SchnapsenClosedStock) -> Self {
        self.closed_stock = Some(closed_stock);
        self
    }
}

pub fn setup_game_state(options: GameStateOptions) -> SchnapsenHandState<SchnapsenCard> {
    // let mut state = SchnapsenState::new(options.starting_player, options.num_players, 0);
    let mut state = SchnapsenHandState::new(0, options.num_players);

    state.set_current_player_idx(Some(options.starting_player));

    if let Some(deck) = options.deck {
        *DeckState::get_mut_deck(&mut state) = deck;
    }

    if let Some(trick) = options.trick {
        for card in trick {
            TrickState::clear_trick(&mut state);
            TrickState::play_card(&mut state, card);
        }
    }

    if let Some(trump) = options.trump {
        match trump {
            SetTrump::Card(trump) => TrumpState::swap_trump_card(&mut state, trump),
            SetTrump::Suit(suit) => {
                TrumpState::swap_trump_card(
                    &mut state,
                    SchnapsenCard::new(suit, SchnapsenValue::Jack),
                );
                TrumpState::take_trump_card(&mut state)
            }
        };
    }

    if let Some(active_marriage) = options.active_marriage {
        ActiveMarriageState::set_active_marriage(&mut state, active_marriage);
    }

    if let Some(closed_stock) = options.closed_stock {
        CloseStockState::close_stock(&mut state, closed_stock);
    }

    state
}

pub fn add_current_player_cards(
    state: &mut SchnapsenHandState<SchnapsenCard>,
    hand: Vec<SchnapsenCard>,
) {
    let player = GameState::get_mut_current_player(state).unwrap();
    PlayerState::add_cards_to_hand(player, hand);
}
