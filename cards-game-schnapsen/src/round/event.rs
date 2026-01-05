#[derive(Debug)]
pub enum RoundEvent {
    Started { round: usize },
    NextDealer(usize),
    HandCreated,
    HandPointsAwarded { player: usize, points: u8 },
    Ended { winner: usize },
}
