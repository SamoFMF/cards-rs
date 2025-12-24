use cards_game::card::common::CommonCard;

#[derive(Debug)]
pub enum TrickEvent<C: CommonCard> {
    Started { leader: usize },
    CardPlayed { player: usize, card: C },
    ResetActiveMarriage,
    Ended { winner: usize, points: C::Score },
}
