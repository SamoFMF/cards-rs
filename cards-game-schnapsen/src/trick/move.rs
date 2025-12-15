use cards_game::card::common::CommonCard;
use cards_game::r#move::Move;

#[derive(Debug, PartialEq)]
pub struct TrickMove<C: CommonCard>(pub C);

impl<C: CommonCard> Move<C> for TrickMove<C> {}
