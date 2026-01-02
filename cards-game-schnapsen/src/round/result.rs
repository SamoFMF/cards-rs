use crate::common::event::GameEvent;
use crate::common::result::SchnapsenResult;

pub type RoundStartResult<C> = SchnapsenResult<GameEvent<C>, ()>;
pub type RoundPlayResult<C> = SchnapsenResult<GameEvent<C>, RoundOutcome>;

#[derive(Debug)]
pub enum RoundOutcome {
    InProgress,
    Over { winner: usize },
}
