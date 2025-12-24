use crate::common::result::SchnapsenResult;

pub type HandStartResult<C> = SchnapsenResult<C, ()>;
pub type HandPlayResult<C> = SchnapsenResult<C, HandOutcome>;

#[derive(Debug)]
pub enum HandOutcome {
    InProgress,
    Over { winner: usize, points: u8 },
}
