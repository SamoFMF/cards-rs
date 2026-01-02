use cards_game::card::Card;
use cards_game::card::common::Suit;
use cards_game::state::common::{CapturedCardsState, DeclaredMarriageState, PointsState};
use cards_game::state::player::PlayerState;

#[derive(Clone)]
pub struct SchnapsenPlayer<C: Card> {
    pub hand: Vec<C>,
    pub tricks: Vec<C>,
    pub marriages: Vec<Suit>,
    pub points: C::Score,
    pub round_points: u8,
}

impl<C: Card> SchnapsenPlayer<C> {
    pub fn new() -> Self {
        Self {
            hand: vec![],
            tricks: vec![],
            marriages: vec![],
            points: C::Score::default(),
            round_points: 0,
        }
    }

    #[cfg(test)]
    pub fn new_test(hand: Vec<C>, tricks: Vec<C>, marriages: Vec<Suit>, score: C::Score) -> Self {
        Self {
            hand,
            tricks,
            marriages,
            points: score,
            round_points: 0,
        }
    }
}

impl<C: Card> Default for SchnapsenPlayer<C> {
    fn default() -> Self {
        SchnapsenPlayer {
            hand: vec![],
            tricks: vec![],
            marriages: vec![],
            points: C::Score::default(),
            round_points: 0,
        }
    }
}

impl<C: Card> PlayerState for SchnapsenPlayer<C> {
    type Card = C;

    fn get_hand(&self) -> &[Self::Card] {
        &self.hand
    }

    fn get_mut_hand(&mut self) -> &mut Vec<Self::Card> {
        &mut self.hand
    }

    fn get_points(&self) -> <Self::Card as Card>::Score {
        self.points
    }

    fn add_points(&mut self, points: <Self::Card as Card>::Score) {
        self.points = self.points + points;
    }

    fn sub_points(&mut self, _points: <Self::Card as Card>::Score) {
        unimplemented!("Functionality not supported");
    }
}

impl<C: Card> PointsState for SchnapsenPlayer<C> {
    type Points = u8;

    fn get_points(&self, _player: usize) -> Self::Points {
        self.round_points
    }

    fn add_points(&mut self, _player: usize, points: Self::Points) {
        self.round_points += points;
    }

    fn set_points(&mut self, _player: usize, points: Self::Points) {
        self.round_points = points;
    }
}

impl<C: Card> CapturedCardsState for SchnapsenPlayer<C> {
    type Card = C;

    fn get_captured_cards(&self) -> &[Self::Card] {
        &self.tricks
    }

    fn get_mut_captured_cards(&mut self) -> &mut Vec<Self::Card> {
        &mut self.tricks
    }
}

impl<C: Card> DeclaredMarriageState for SchnapsenPlayer<C> {
    type Suit = Suit;

    fn get_marriages(&self) -> &[Self::Suit] {
        &self.marriages
    }

    fn get_mut_marriages(&mut self) -> &mut Vec<Self::Suit> {
        &mut self.marriages
    }

    fn add_marriage(&mut self, marriage: Self::Suit) {
        self.marriages.push(marriage)
    }
}

#[cfg(test)]
mod tests {
    use crate::common::card::{SchnapsenCard, SchnapsenValue};

    use super::*;

    // region:PlayerState
    #[test]
    fn test_add_remove_card_from_hand() {
        let mut player = SchnapsenPlayer::default();
        assert!(PlayerState::get_hand(&player).is_empty());

        let card1 = SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Jack);
        let card2 = SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::Queen);

        PlayerState::add_card_to_hand(&mut player, card1);
        assert_eq!(1, PlayerState::get_hand(&player).len());
        assert!(PlayerState::get_hand(&player).contains(&card1));

        let removed = PlayerState::remove_card(&mut player, &card1);
        assert_eq!(Some(card1), removed);
        assert!(PlayerState::get_hand(&player).is_empty());

        let removed = PlayerState::remove_card(&mut player, &card2);
        assert!(removed.is_none());
    }

    #[test]
    fn test_add_cards_to_hand() {
        let mut player = SchnapsenPlayer::default();
        assert!(PlayerState::get_hand(&player).is_empty());

        let card1 = SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Jack);
        let card2 = SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::Queen);
        let cards = vec![card1, card2];

        PlayerState::add_cards_to_hand(&mut player, cards);
        assert_eq!(2, PlayerState::get_hand(&player).len());
        assert!(PlayerState::get_hand(&player).contains(&card1));
        assert!(PlayerState::get_hand(&player).contains(&card2));
    }
    // endregion

    // region:CapturedCardState
    #[test]
    fn test_captured_cards() {
        let mut player = SchnapsenPlayer::default();
        assert!(CapturedCardsState::get_captured_cards(&player).is_empty());

        let cards = vec![
            SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Jack),
            SchnapsenCard::new(Suit::Diamonds, SchnapsenValue::Queen),
        ];

        CapturedCardsState::add_captured_cards(&mut player, cards);
        assert_eq!(2, CapturedCardsState::get_captured_cards(&player).len());

        CapturedCardsState::clear_captured_cards(&mut player);
        assert!(CapturedCardsState::get_captured_cards(&player).is_empty());
    }
    // endregion

    // region:DeclaredMarriageState
    #[test]
    fn test_add_marriage() {
        let mut player: SchnapsenPlayer<SchnapsenCard> = SchnapsenPlayer::default();
        assert!(DeclaredMarriageState::get_marriages(&player).is_empty());

        DeclaredMarriageState::add_marriage(&mut player, Suit::Hearts);
        assert_eq!(1, DeclaredMarriageState::get_marriages(&player).len());
        assert!(DeclaredMarriageState::get_marriages(&player).contains(&Suit::Hearts));

        DeclaredMarriageState::add_marriage(&mut player, Suit::Clubs);
        assert_eq!(2, DeclaredMarriageState::get_marriages(&player).len());
        assert!(DeclaredMarriageState::get_marriages(&player).contains(&Suit::Hearts));
        assert!(DeclaredMarriageState::get_marriages(&player).contains(&Suit::Clubs));
    }
    // endregion
}
