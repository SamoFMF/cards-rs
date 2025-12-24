use crate::common::result::SchnapsenResult;
use cards_game::card::common::CommonCard;

pub type TrickStartResult<C> = SchnapsenResult<C, ()>;
pub type TrickPlayResult<C> = SchnapsenResult<C, TrickOutcome<C>>;

#[derive(Debug)]
pub enum TrickOutcome<C: CommonCard> {
    InProgress,
    Over {
        winner: usize,
        trick: Vec<C>,
        points: C::Score,
    },
}
