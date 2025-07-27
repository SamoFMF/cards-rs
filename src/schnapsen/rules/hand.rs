use crate::card::Card;
use crate::card::common::{CommonCard, Suit};
use crate::rules::GameRules;
use crate::schnapsen::card::SchnapsenCard;
use crate::schnapsen::r#move::SchnapsenMove;
use crate::schnapsen::result::{HandPlayResult, TrickPlayResult};
use crate::schnapsen::rules::SchnapsenError;
use crate::schnapsen::rules::trick::SchnapsenTrickRules;
use crate::schnapsen::state::SchnapsenClosedStock;
use crate::state::common::{
    ActiveMarriageState, CapturedCardsState, CloseStockState, DeckState, DeclaredMarriageState,
    TrickState, TrumpState,
};
use crate::state::game::GameState;
use crate::state::player::PlayerState;

const WIN_CONDITION: u8 = 66;
const DOUBLE_POINTS: u8 = 33;

pub struct SchnapsenHandRules;

impl SchnapsenHandRules {
    fn is_winner<P, S>(state: &S, player: usize) -> bool
    where
        P: PlayerState<Card = SchnapsenCard>
            + CapturedCardsState<Card = SchnapsenCard>
            + DeclaredMarriageState<Suit = <SchnapsenCard as CommonCard>::Suit>,
        S: GameState<Player = P>
            + TrickState<Card = SchnapsenCard, Player = P>
            + TrumpState<Card = SchnapsenCard, Player = P>
            + DeckState<Card = SchnapsenCard>
            + ActiveMarriageState<Suit = Suit>
            + CloseStockState<Card = SchnapsenCard, ClosedStockState = SchnapsenClosedStock>,
    {
        SchnapsenHandRules::get_player_score(state, player) > WIN_CONDITION
    }

    fn is_hand_over<P, S>(state: &S) -> bool
    where
        P: PlayerState<Card = SchnapsenCard>,
        S: GameState<Player = P>
            + TrumpState<Card = SchnapsenCard, Player = P>
            + DeckState<Card = SchnapsenCard>,
    {
        GameState::get_players(state)
            .iter()
            .all(|player| PlayerState::get_hand(player).is_empty())
    }
}

impl<P, S> GameRules<S> for SchnapsenHandRules
where
    P: PlayerState<Card = SchnapsenCard>
        + CapturedCardsState<Card = SchnapsenCard>
        + DeclaredMarriageState<Suit = <SchnapsenCard as CommonCard>::Suit>,
    S: GameState<Player = P>
        + TrickState<Card = SchnapsenCard, Player = P>
        + TrumpState<Card = SchnapsenCard, Player = P>
        + DeckState<Card = SchnapsenCard>
        + ActiveMarriageState<Suit = Suit>
        + CloseStockState<Card = SchnapsenCard, ClosedStockState = SchnapsenClosedStock>,
{
    type Card = SchnapsenCard;
    type Move = SchnapsenMove<SchnapsenCard>;
    type PlayMoveResult = HandPlayResult;
    type Error = SchnapsenError<SchnapsenCard, Self::Move>;
    type Score = <SchnapsenCard as Card>::Score;

    fn start(state: &mut S, dealer: usize) {
        DeckState::shuffle(state);
        let num_players = GameState::get_player_count(state);

        // Deal 5 cards to each player
        for i in 0..num_players {
            let player_idx = (dealer + i + 1) % num_players;
            let cards = DeckState::draw_cards(state, 5);
            let player = &mut GameState::get_mut_players(state)[player_idx];
            PlayerState::add_cards_to_hand(player, cards);
        }

        // Set trump card
        let trump_card = DeckState::draw_card(state).unwrap();
        TrumpState::swap_trump_card(state, trump_card);

        // Set current player
        let current_player = (dealer + 1) % num_players;
        GameState::set_current_player_idx(state, Some(current_player));
    }

    fn get_player_score(state: &S, player: usize) -> Self::Score {
        let player = &GameState::get_players(state)[player];
        let mut score = CapturedCardsState::get_captured_cards(player)
            .iter()
            .map(|card| card.get_score())
            .sum();

        if score > 0 {
            let trump_suit = TrumpState::get_trump_suit(state);
            score += DeclaredMarriageState::get_marriages(player)
                .iter()
                .map(|suit| if suit == trump_suit { 40 } else { 20 })
                .sum::<Self::Score>();
        }

        score
    }

    fn get_legal_moves(state: &S, player: usize) -> Vec<Self::Move> {
        SchnapsenTrickRules::get_legal_moves(state, player)
    }

    fn play_move(
        state: &mut S,
        player: usize,
        r#move: Self::Move,
    ) -> Result<Self::PlayMoveResult, Self::Error> {
        let result = match SchnapsenTrickRules::play_move(state, player, r#move)? {
            TrickPlayResult::Continue => HandPlayResult::Continue,
            TrickPlayResult::Marriage => {
                if Self::is_winner(state, player) {
                    GameState::set_current_player_idx(state, None);
                    HandPlayResult::Over(player)
                } else {
                    HandPlayResult::Continue
                }
            }
            TrickPlayResult::Over(winner) => {
                if Self::is_winner(state, winner) {
                    GameState::set_current_player_idx(state, None);
                    HandPlayResult::Over(winner)
                } else if Self::is_hand_over(state) {
                    let winner = match CloseStockState::get_closed_state(state) {
                        Some(closed_stock) => {
                            GameState::set_current_player_idx(state, Some(closed_stock.player));
                            SchnapsenHandRules::next_player(state).unwrap()
                        }
                        None => winner,
                    };
                    GameState::set_current_player_idx(state, None);
                    HandPlayResult::Over(winner)
                } else {
                    GameState::set_current_player_idx(state, Some(winner));

                    // Draw cards
                    if !DeckState::get_deck(state).is_empty() && !CloseStockState::is_closed(state)
                    {
                        for _ in 0..GameState::get_players(state).len() {
                            let card = DeckState::draw_card(state)
                                .or_else(|| TrumpState::take_trump_card(state))
                                .unwrap(); // Safe to unwrap - either deck is not empty or trump card is not None
                            let player = GameState::get_mut_current_player(state).unwrap(); // Safe to unwrap, we set current player to Some(winner) and then go to next player on each iteration
                            PlayerState::add_card_to_hand(player, card);
                            SchnapsenHandRules::next_player(state);
                        }
                    }

                    HandPlayResult::Continue
                }
            }
        };

        Ok(result)
    }
}
