use crate::common::card::SchnapsenCardScore;

pub mod player;

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct SchnapsenClosedStock {
    pub player: usize,
    pub opponent_points: SchnapsenCardScore,
}
