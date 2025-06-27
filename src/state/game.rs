use crate::card::Card;
use crate::state::player::PlayerState;

pub trait GameState {
    type Card: Card;
    type Player: PlayerState;

    fn get_player_count(&self) -> usize;

    fn get_players(&self) -> &[Self::Player];

    fn get_mut_players(&mut self) -> &mut Vec<Self::Player>;

    fn get_current_player_idx(&self) -> Option<usize>;

    fn set_current_player_idx(&mut self, player: Option<usize>);

    fn get_current_player(&self) -> Option<&Self::Player>;

    fn get_mut_current_player(&mut self) -> Option<&mut Self::Player>;
}
