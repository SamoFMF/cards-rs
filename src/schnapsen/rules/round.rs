use crate::card::Card;
use crate::card::common::CommonCard;
use crate::rules::GameRules;
use crate::schnapsen::card::SchnapsenCard;
use crate::schnapsen::r#move::SchnapsenMove;
use crate::schnapsen::result::{RoundPlayResult, TrickPlayResult};
use crate::schnapsen::rules::SchnapsenError;
use crate::schnapsen::rules::trick::SchnapsenTrickRules;
use crate::state::common::{CapturedCardsState, DeckState, MarriageState, TrickState, TrumpState};
use crate::state::game::GameState;
use crate::state::player::PlayerState;

const WIN_CONDITION: u8 = 66;
const DOUBLE_POINTS: u8 = 33;

pub struct SchnapsenRoundRules;

impl SchnapsenRoundRules {
    fn is_winner<P, S>(state: &S, player: usize) -> bool
    where
        P: PlayerState<Card = SchnapsenCard>
            + CapturedCardsState<Card = SchnapsenCard>
            + MarriageState<Suit = <SchnapsenCard as CommonCard>::Suit>,
        S: GameState<Card = SchnapsenCard, Player = P>
            + TrickState<Card = SchnapsenCard, Player = P>
            + TrumpState<Card = SchnapsenCard, Player = P>
            + DeckState<Card = SchnapsenCard>,
    {
        SchnapsenRoundRules::get_player_score(state, player) > WIN_CONDITION
    }

    fn is_round_over<P, S>(state: &S) -> bool
    where
        P: PlayerState<Card = SchnapsenCard>,
        S: GameState<Card = SchnapsenCard, Player = P>
            + TrumpState<Card = SchnapsenCard, Player = P>
            + DeckState<Card = SchnapsenCard>,
    {
        let can_draw = if TrumpState::is_closed(state) {
            false
        } else {
            DeckState::get_deck(state).len() == 0
        };

        can_draw
            || GameState::get_players(state)
                .iter()
                .all(|player| PlayerState::get_hand(player).len() == 0)
    }
}

impl<P, S> GameRules<S> for SchnapsenRoundRules
where
    P: PlayerState<Card = SchnapsenCard>
        + CapturedCardsState<Card = SchnapsenCard>
        + MarriageState<Suit = <SchnapsenCard as CommonCard>::Suit>,
    S: GameState<Card = SchnapsenCard, Player = P>
        + TrickState<Card = SchnapsenCard, Player = P>
        + TrumpState<Card = SchnapsenCard, Player = P>
        + DeckState<Card = SchnapsenCard>,
{
    type Move = SchnapsenMove<SchnapsenCard>;
    type PlayMoveResult = RoundPlayResult;
    type Error = SchnapsenError<SchnapsenCard, Self::Move>;
    type Score = <SchnapsenCard as Card>::Score;

    fn get_player_score(state: &S, player: usize) -> Self::Score {
        let player = &GameState::get_players(state)[player];
        let mut score = PlayerState::get_hand(player)
            .iter()
            .map(|card| card.get_score())
            .sum();

        if score > 0 {
            let trump_suit = TrumpState::get_trump_card(state).get_suit();
            score += MarriageState::get_marriages(player)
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
            TrickPlayResult::Continue => RoundPlayResult::Continue,
            TrickPlayResult::NextPlayer => {
                SchnapsenRoundRules::next_player(state);
                RoundPlayResult::Continue
            }
            TrickPlayResult::Marriage => {
                if Self::is_winner(state, player) {
                    RoundPlayResult::Over(player)
                } else {
                    RoundPlayResult::Continue
                }
            }
            TrickPlayResult::Over(winner) => {
                // todo: win conditions for closed stock are missing (winner not necessarily `winner`)
                if Self::is_winner(state, winner) || Self::is_round_over(state) {
                    GameState::set_current_player_idx(state, None);
                    RoundPlayResult::Over(winner)
                } else {
                    GameState::set_current_player_idx(state, Some(winner));
                    RoundPlayResult::Continue
                }
            }
        };

        Ok(result)
    }
}
