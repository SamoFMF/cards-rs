#[derive(Debug)]
pub enum RoundEvent {
    Started { round: usize },
    HandPointsAwarded { player: usize, points: u8 },
    Ended { winner: usize },
}
