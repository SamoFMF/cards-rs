use std::fmt::Debug;
use std::ops::{Add, Sub};

pub mod common;

pub trait Card: Debug + PartialEq {
    type Score: Add<Output = Self::Score> + Sub + Copy + Default + PartialEq;

    fn get_score(&self) -> Self::Score;
}
