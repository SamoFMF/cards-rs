use std::fmt::Debug;

use crate::card::Card;
use crate::r#move::Move;
use crate::state::game::GameState;
use crate::utils::get_next_player;

pub trait GameRules<S: GameState> {
    type Card: Card;
    type Move: Move<Self::Card>;
    type StartResult;
    type PlayMoveResult;
    type Error: From<Self::Move> + Debug;
    type Score: Copy + PartialEq;
    type Context;

    fn start(state: &mut S, ctx: Self::Context) -> Self::StartResult;

    fn next_player(state: &mut S) -> Option<usize> {
        let next_player_idx = state
            .get_current_player_idx()
            .map(|player| get_next_player(player, state.get_player_count()));
        state.set_current_player_idx(next_player_idx);

        next_player_idx
    }

    fn get_player_score(state: &S, player: usize) -> Self::Score;

    fn get_legal_moves(state: &S, player: usize) -> Vec<Self::Move>;

    fn validate_move(state: &S, player: usize, r#move: &Self::Move) -> bool {
        Self::get_legal_moves(state, player).contains(r#move)
    }

    fn play_move(
        state: &mut S,
        player: usize,
        r#move: Self::Move,
    ) -> Result<Self::PlayMoveResult, Self::Error>;

    fn is_game_over(state: &S) -> bool {
        state.get_current_player().is_none()
    }
}
