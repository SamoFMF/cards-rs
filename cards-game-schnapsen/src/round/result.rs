use crate::common::result::SchnapsenResult;

pub type RoundStartResult<C> = SchnapsenResult<C, ()>;
pub type RoundPlayResult<C> = SchnapsenResult<C, RoundOutcome>;

#[derive(Debug)]
pub enum RoundOutcome {
    InProgress,
    Over { winner: usize },
}
