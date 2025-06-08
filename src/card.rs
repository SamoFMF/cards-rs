use std::fmt::Debug;

pub trait Card {
    type Score: Debug + Default + Eq + PartialEq + PartialOrd + Ord + Copy;

    fn get_score(&self) -> Self::Score;
}
