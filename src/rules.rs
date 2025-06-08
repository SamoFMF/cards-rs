use crate::r#move::Move;
use crate::state::State;

pub trait Rules<S: State> {
    type Move: Move<S::Card>;
    type PlayMoveResult;

    fn get_legal_moves(state: &S) -> Vec<Self::Move>;

    fn validate_move(state: &S, r#move: &Self::Move) -> bool {
        Self::get_legal_moves(state).contains(r#move)
    }

    fn apply_move(state: &mut S, r#move: Self::Move) -> Self::PlayMoveResult;

    fn play_move(state: &mut S, r#move: Self::Move) -> Self::PlayMoveResult {
        if !Self::validate_move(state, &r#move) {
            panic!("TODO: Handle illegal move");
        }

        Self::apply_move(state, r#move)
    }

    fn is_game_over(state: &mut S) -> bool;
}
