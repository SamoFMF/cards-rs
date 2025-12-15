use crate::common::card::SchnapsenCard;
use cards_game::card::Card;
use cards_game::card::common::CommonCard;

pub fn eval_marriage(
    suit: &<SchnapsenCard as CommonCard>::Suit,
    trump_suit: &<SchnapsenCard as CommonCard>::Suit,
) -> <SchnapsenCard as Card>::Score {
    if suit == trump_suit { 40 } else { 20 }
}
