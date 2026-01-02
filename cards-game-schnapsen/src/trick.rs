use cards_game::card::Card;
use cards_game::card::common::CommonCard;
use cards_game::state::common::{CloseStockState, DeckState, TrickState, TrumpState};
use cards_game::state::game::GameState;
use cards_game::state::player::PlayerState;
use std::iter::Sum;

pub struct SchnapsenTrickLogic;

impl SchnapsenTrickLogic {
    fn get_trick_winner<C>(trick: &[C], trump_suit: &C::Suit) -> usize
    where
        C: CommonCard,
        C::Rank: Copy + Into<u8>,
    {
        let played_suit = trick[0].get_suit();
        trick
            .iter()
            .enumerate()
            .max_by_key(|(_, card)| {
                let added_value = if card.get_suit() == trump_suit {
                    40
                } else if card.get_suit() == played_suit {
                    20
                } else {
                    0
                };
                // card.get_rank() as u8 + added_value
                let card_rank: u8 = (*card.get_rank()).into();
                card_rank + added_value
            })
            .unwrap()
            .0
    }

    pub fn calculate_score<C>(trick: &[C]) -> C::Score
    where
        C: CommonCard,
        C::Score: Sum,
    {
        trick.iter().map(|card| card.get_score()).sum()
    }

    pub fn get_legal_moves<C, P, S>(player: usize, state: &S) -> Vec<C>
    where
        C: CommonCard + Copy,
        <C as Card>::Score: PartialOrd,
        P: PlayerState<Card = C>,
        S: GameState<Player = P>
            + DeckState<Card = C>
            + TrickState<Card = C>
            + TrumpState<Card = C>
            + CloseStockState<Card = C>,
    {
        match state.get_current_player_idx() {
            Some(current_player) if player == current_player => {}
            _ => return Vec::new(),
        }

        let player_hand = state.get_players()[player].get_hand();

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
                        if card.get_suit() == played_card.get_suit() {
                            if card.get_score() > played_card.get_score() {
                                ClosedStockRule::Higher
                            } else {
                                ClosedStockRule::Lower
                            }
                        } else if card.get_suit() == trump_suit {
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

            let cards = player_hand
                .iter()
                .filter(|card| match rule {
                    ClosedStockRule::Higher => {
                        card.get_suit() == played_card.get_suit()
                            && card.get_score() > played_card.get_score()
                    }
                    ClosedStockRule::Lower => card.get_suit() == played_card.get_suit(),
                    ClosedStockRule::Trump => card.get_suit() == trump_suit,
                    ClosedStockRule::Any => true,
                })
                .map(|card| *card)
                .collect();

            return cards;
        }

        // First to move
        player_hand.iter().copied().collect()
    }

    pub fn get_winner<C, S>(state: &S) -> Option<usize>
    where
        C: CommonCard,
        C::Rank: Copy + Into<u8>,
        S: GameState + TrickState<Card = C> + TrumpState<Card = C>,
    {
        let trick = state.get_trick_cards();
        if trick.len() == state.get_player_count() {
            let trump_suit = state.get_trump_suit();
            let mut winner = Self::get_trick_winner(trick, trump_suit);

            // Shift winner based on current player (last to make a move) | (c + w + 1) % n
            winner += GameState::get_current_player_idx(state).unwrap() + 1;
            winner %= GameState::get_player_count(state);

            Some(winner)
        } else {
            None
        }
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum ClosedStockRule {
    Higher,
    Lower,
    Trump,
    Any,
}

#[cfg(test)]
mod tests {
    use crate::trick::ClosedStockRule;

    #[test]
    fn test_closed_stock_rules() {
        assert!(ClosedStockRule::Higher < ClosedStockRule::Lower);
        assert!(ClosedStockRule::Lower < ClosedStockRule::Trump);
        assert!(ClosedStockRule::Trump < ClosedStockRule::Any);
    }
}
