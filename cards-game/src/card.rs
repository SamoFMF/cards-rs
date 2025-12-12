use std::fmt::Debug;

pub mod common;

pub trait Card: Debug + PartialEq {
    type Score: Copy + PartialEq;

    fn get_score(&self) -> Self::Score;
}
