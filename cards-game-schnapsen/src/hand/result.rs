use crate::common::result::SchnapsenResult;
use crate::hand::event::HandEvent;

pub type HandStartResult<C> = SchnapsenResult<HandEvent<C>, ()>;
pub type HandPlayResult<C> = SchnapsenResult<HandEvent<C>, HandOutcome>;

#[derive(Debug)]
pub enum HandOutcome {
    InProgress,
    Over { winner: usize, points: u8 },
}
