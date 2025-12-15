use cards_game::card::common::CommonCard;
use cards_game::r#move::Move;

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum SchnapsenMove<C: CommonCard> {
    Card(C),
    Marriage(C::Suit),
    TrumpSwap,
    CloseStock,
}

impl<C: CommonCard> Move<C> for SchnapsenMove<C> {}
