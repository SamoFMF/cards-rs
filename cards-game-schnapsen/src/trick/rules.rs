use crate::common::card::{SchnapsenCard, SchnapsenValue};
use crate::common::error::SchnapsenError;
use crate::common::event::GameEvent;
use crate::state::SchnapsenClosedStock;
use crate::trick::context::TrickContext;
use crate::trick::event::TrickEvent;
use crate::trick::r#move::TrickMove;
use crate::trick::result::{TrickOutcome, TrickPlayResult, TrickStartResult};
use cards_game::card::Card;
use cards_game::card::common::{CommonCard, Suit};
use cards_game::rules::GameRules;
use cards_game::state::common::{
    ActiveMarriageState, CloseStockState, DeckState, TrickState, TrumpState,
};
use cards_game::state::game::GameState;
use cards_game::state::player::PlayerState;
use std::iter::Sum;

pub struct SchnapsenTrickRules;

impl SchnapsenTrickRules {
    fn end_trick<S>(state: &mut S) -> (usize, Vec<SchnapsenCard>)
    where
        S: GameState + TrickState<Card = SchnapsenCard> + TrumpState<Card = SchnapsenCard>,
    {
        let trump_suit = *state.get_trump_suit();
        let trick = state.clear_trick();
        let mut winner = Self::get_trick_winner(&trick, trump_suit);

        // Shift winner based on current player (last to make a move) | (c + w + 1) % n
        winner += GameState::get_current_player_idx(state).unwrap() + 1;
        winner %= GameState::get_player_count(state);

        (winner, trick)
    }

    fn get_trick_winner(trick: &[SchnapsenCard], trump_suit: Suit) -> usize {
        let played_suit = trick[0].suit;
        trick
            .iter()
            .enumerate()
            .max_by_key(|(_, card)| {
                let added_value = if card.suit == trump_suit {
                    40
                } else if card.suit == played_suit {
                    20
                } else {
                    0
                };
                card.rank as u8 + added_value
            })
            .unwrap()
            .0
    }

    fn calculate_score<C>(trick: &[C]) -> C::Score
    where
        C: CommonCard,
        C::Score: Sum,
    {
        trick.iter().map(|card| card.get_score()).sum()
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum ClosedStockRule {
    Higher,
    Lower,
    Trump,
    Any,
}

impl<P, S> GameRules<S> for SchnapsenTrickRules
where
    P: PlayerState<Card = SchnapsenCard>,
    S: GameState<Player = P>
        + TrickState<Card = SchnapsenCard, Player = P>
        + TrumpState<Card = SchnapsenCard, Player = P>
        + DeckState<Card = SchnapsenCard>
        + ActiveMarriageState<Suit = Suit>
        + CloseStockState<Card = SchnapsenCard, ClosedStockState = SchnapsenClosedStock>,
{
    type Card = SchnapsenCard;
    type Move = TrickMove<SchnapsenCard>;
    type StartResult = TrickStartResult<SchnapsenCard>;
    type PlayMoveResult = TrickPlayResult<SchnapsenCard>;
    type Error = SchnapsenError<SchnapsenCard, Self::Move>;
    type Score = <SchnapsenCard as Card>::Score;
    type Context = TrickContext;

    #[allow(unused_variables)]
    fn start(state: &mut S, ctx: Self::Context) -> Self::StartResult {
        let Self::Context { leader } = ctx;

        state.reset();
        state.set_current_player_idx(Some(leader));

        let events = vec![
            TrickEvent::Started { leader }.into(),
            GameEvent::PlayerToMove(leader),
        ];

        TrickStartResult {
            outcome: (),
            events,
        }
    }

    #[allow(unused_variables)]
    fn get_player_score(state: &S, player: usize) -> Self::Score {
        unimplemented!("No player score available at this level.")
    }

    fn get_legal_moves(state: &S, player: usize) -> Vec<Self::Move> {
        match state.get_current_player_idx() {
            Some(current_player) if player == current_player => {}
            _ => return Vec::new(),
        }

        let player_hand = state.get_players()[player].get_hand();
        if let Some(suit) = state.get_active_marriage() {
            // Active marriage, must play either Q or K of matching suit
            return player_hand
                .iter()
                .filter(|card| card.get_suit() == suit)
                .filter(|card| {
                    *card.get_rank() == SchnapsenValue::King
                        || *card.get_rank() == SchnapsenValue::Queen
                })
                .map(|card| TrickMove(*card))
                .collect();
        }

        if let Some(played_card) = state.get_trick_cards().first() {
            // Active trick - not first to play
            let trump_suit = state.get_trump_suit();
            let rule = if state.is_closed() || state.get_deck().is_empty() {
                // Stock closed / deck empty.
                // Apply the first available rule:
                // 1. play a higher card of the same suit,
                // 2. play a lower card of the same suit,
                // 3. play a trump
                // 4. play anything
                player_hand
                    .iter()
                    .map(|card| {
                        if card.suit == played_card.suit {
                            if card.get_score() > played_card.get_score() {
                                ClosedStockRule::Higher
                            } else {
                                ClosedStockRule::Lower
                            }
                        } else if card.suit == *trump_suit {
                            ClosedStockRule::Trump
                        } else {
                            ClosedStockRule::Any
                        }
                    })
                    .min()
                    .unwrap_or(ClosedStockRule::Any)
            } else {
                ClosedStockRule::Any
            };

            let moves = player_hand
                .iter()
                .filter(|card| match rule {
                    ClosedStockRule::Higher => {
                        card.suit == played_card.suit && card.get_score() > played_card.get_score()
                    }
                    ClosedStockRule::Lower => card.suit == played_card.suit,
                    ClosedStockRule::Trump => card.suit == *trump_suit,
                    ClosedStockRule::Any => true,
                })
                .map(|card| TrickMove(*card))
                .collect();

            return moves;
        }

        // First to move
        player_hand.iter().map(|card| TrickMove(*card)).collect()
    }

    fn play_move(
        state: &mut S,
        player: usize,
        r#move: Self::Move,
    ) -> Result<Self::PlayMoveResult, Self::Error> {
        if !Self::validate_move(state, player, &r#move) {
            return Err(Self::Error::from(r#move));
        }

        let mut events = Vec::new();
        let TrickMove(card) = r#move;

        state.get_mut_current_player().unwrap().remove_card(&card);
        state.play_card(card);

        events.push(TrickEvent::CardPlayed { player, card }.into());

        if state.get_active_marriage().is_some() {
            state.reset_active_marriage();
            events.push(TrickEvent::ResetActiveMarriage.into());
        }

        let outcome = if TrickState::get_trick_cards(state).len()
            != GameState::get_player_count(state)
        {
            let next_player = Self::next_player(state).expect("safe: current player is not `None`");
            events.push(GameEvent::PlayerToMove(next_player));
            TrickOutcome::InProgress
        } else {
            let (winner, trick) = Self::end_trick(state);
            let points = Self::calculate_score(&trick);
            events.push(TrickEvent::Ended { winner, points }.into());
            TrickOutcome::Over {
                winner,
                trick,
                points,
            }
        };

        Ok(TrickPlayResult { outcome, events })
    }
}

#[cfg(test)]
mod tests {
    use crate::trick::rules::ClosedStockRule;

    #[test]
    fn test_closed_stock_rules() {
        assert!(ClosedStockRule::Higher < ClosedStockRule::Lower);
        assert!(ClosedStockRule::Lower < ClosedStockRule::Trump);
        assert!(ClosedStockRule::Trump < ClosedStockRule::Any);
    }
}
