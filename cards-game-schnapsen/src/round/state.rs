use crate::hand::HandId;
use crate::hand::state::SchnapsenHandState;
use crate::state::player::SchnapsenPlayer;
use cards_game::card::common::CommonCard;
use cards_game::deck::Deck;
use cards_game::state::RngState;
use cards_game::state::common::{PointsState, RoundState};
use cards_game::state::game::GameState;

pub struct SchnapsenRoundState<C: CommonCard, const N: usize> {
    pub points: [u8; N],
    pub dealer: usize,
    pub hand: SchnapsenHandState<C>,
    pub hand_counter: usize,
    pub rng_seed: u64,
}

impl<C: CommonCard + Deck, const N: usize> SchnapsenRoundState<C, N> {
    pub fn new(rng_seed: u64) -> Self {
        let dealer = 0;
        let hand_counter = 0;

        Self {
            points: [0; N],
            dealer,
            hand: SchnapsenHandState::new(0, N),
            hand_counter,
            rng_seed,
        }
    }
}

impl<C: CommonCard, const N: usize> PointsState for SchnapsenRoundState<C, N> {
    type Points = u8;

    fn get_points(&self, player: usize) -> Self::Points {
        self.points[player]
    }

    fn add_points(&mut self, player: usize, points: Self::Points) {
        self.points[player] += points;
    }

    fn set_points(&mut self, player: usize, points: Self::Points) {
        self.points[player] = points;
    }
}

impl<C: CommonCard + Deck, const N: usize> RoundState for SchnapsenRoundState<C, N> {
    type Hand = SchnapsenHandState<C>;
    type HandId = HandId;

    fn get_dealer(&self) -> usize {
        self.dealer
    }

    fn set_dealer(&mut self, dealer: usize) {
        self.dealer = dealer;
    }

    fn new_hand(&mut self) -> Self::HandId {
        self.hand_counter += 1;
        self.hand = SchnapsenHandState::new(self.hand_counter, N);

        self.hand_counter
    }

    fn get_hand(&self) -> &Self::Hand {
        &self.hand
    }

    fn get_mut_hand(&mut self) -> &mut Self::Hand {
        &mut self.hand
    }
}

// todo: which parts of this are actually relevant?
impl<C: CommonCard, const N: usize> GameState for SchnapsenRoundState<C, N> {
    type Player = SchnapsenPlayer<C>;

    fn get_player_count(&self) -> usize {
        todo!()
    }

    fn get_players(&self) -> &[Self::Player] {
        todo!()
    }

    fn get_mut_players(&mut self) -> &mut Vec<Self::Player> {
        todo!()
    }

    fn get_current_player_idx(&self) -> Option<usize> {
        todo!()
    }

    fn set_current_player_idx(&mut self, _player: Option<usize>) {
        todo!()
    }

    fn get_current_player(&self) -> Option<&Self::Player> {
        todo!()
    }

    fn get_mut_current_player(&mut self) -> Option<&mut Self::Player> {
        todo!()
    }
}

impl<C: CommonCard, const N: usize> RngState for SchnapsenRoundState<C, N> {
    fn get_seed(&self) -> u64 {
        self.rng_seed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod general {
        use super::*;
        use crate::common::card::SchnapsenCard;

        #[test]
        fn test_new_2_players() {
            let rng_seed = 123;
            let num_players = 2;

            let state: SchnapsenRoundState<SchnapsenCard, 2> = SchnapsenRoundState::new(rng_seed);
            assert_eq!([0, 0], state.points);
            assert_eq!(0, state.dealer);
            assert_eq!(0, state.hand_counter);
            assert_eq!(rng_seed, state.rng_seed);

            assert_eq!(num_players, state.hand.get_player_count());
        }

        #[test]
        fn test_new_3_players() {
            let rng_seed = 123;
            let num_players = 3;

            let state: SchnapsenRoundState<SchnapsenCard, 3> = SchnapsenRoundState::new(rng_seed);
            assert_eq!([0, 0, 0], state.points);
            assert_eq!(0, state.dealer);
            assert_eq!(0, state.hand_counter);
            assert_eq!(rng_seed, state.rng_seed);

            assert_eq!(num_players, state.hand.get_player_count());
        }
    }

    mod round_state {
        use super::*;
        use crate::common::card::SchnapsenCard;
        use cards_game::state::HandState;

        #[test]
        fn test_dealer() {
            let rng_seed = 123;

            let mut state: SchnapsenRoundState<SchnapsenCard, 2> =
                SchnapsenRoundState::new(rng_seed);
            assert_eq!(0, state.get_dealer());

            state.set_dealer(1);
            assert_eq!(1, state.get_dealer());
        }

        #[test]
        fn test_hand() {
            let rng_seed = 123;
            let mut state: SchnapsenRoundState<SchnapsenCard, 2> =
                SchnapsenRoundState::new(rng_seed);

            let hand = state.get_hand();
            assert_eq!(0, hand.get_id());
            assert_eq!(0, state.hand_counter);

            let hand_id = state.new_hand();
            let hand = state.get_hand();
            assert_eq!(hand_id, hand.get_id());
            assert_eq!(hand_id, state.hand_counter);
        }
    }

    mod points_state {
        use super::*;
        use crate::common::card::SchnapsenCard;

        #[test]
        fn test_points() {
            let rng_seed = 123;

            let mut state: SchnapsenRoundState<SchnapsenCard, 2> =
                SchnapsenRoundState::new(rng_seed);
            assert_eq!(0, state.get_points(0));
            assert_eq!(0, state.get_points(1));

            state.add_points(0, 20);
            assert_eq!(20, state.get_points(0));
            assert_eq!(0, state.get_points(1));

            state.set_points(1, 33);
            assert_eq!(20, state.get_points(0));
            assert_eq!(33, state.get_points(1));
        }
    }

    mod rng_state {
        use super::*;
        use crate::common::card::SchnapsenCard;

        #[test]
        fn test_rng_seed() {
            let rng_seed = 123;

            let mut state: SchnapsenRoundState<SchnapsenCard, 2> =
                SchnapsenRoundState::new(rng_seed);
            assert_eq!(rng_seed, state.get_seed());
        }
    }
}
