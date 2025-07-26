use crate::card::Card;
use crate::card::common::{CommonCard, Suit};
use crate::rules::GameRules;
use crate::schnapsen::card::{SchnapsenCard, SchnapsenValue};
use crate::schnapsen::r#move::SchnapsenMove;
use crate::schnapsen::result::TrickPlayResult;
use crate::schnapsen::rules::SchnapsenError;
use crate::state::common::{
    ActiveMarriageState, CapturedCardsState, DeckState, DeclaredMarriageState, TrickState,
    TrumpState,
};
use crate::state::game::GameState;
use crate::state::player::PlayerState;

pub struct SchnapsenTrickRules;

impl SchnapsenTrickRules {
    fn end_trick<P, S>(state: &mut S) -> usize
    where
        P: CapturedCardsState<Card = SchnapsenCard>,
        S: GameState<Player = P>
            + TrickState<Card = SchnapsenCard, Player = P>
            + TrumpState<Card = SchnapsenCard, Player = P>,
    {
        let trump_suit = TrumpState::get_trump_suit(state).clone();
        let trick = TrickState::clear_trick(state);
        let mut winner = Self::get_trick_winner(&trick, trump_suit);

        // Shift winner based on current player (last to make a move) | (c + w + 1) % n
        winner += GameState::get_current_player_idx(state).unwrap() + 1;
        winner %= GameState::get_player_count(state);

        CapturedCardsState::add_captured_cards(
            &mut GameState::get_mut_players(state)[winner],
            trick,
        );

        winner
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
}

impl<P, S> GameRules<S> for SchnapsenTrickRules
where
    P: PlayerState<Card = SchnapsenCard>
        + CapturedCardsState<Card = SchnapsenCard>
        + DeclaredMarriageState<Suit = <SchnapsenCard as CommonCard>::Suit>,
    S: GameState<Player = P>
        + TrickState<Card = SchnapsenCard, Player = P>
        + TrumpState<Card = SchnapsenCard, Player = P>
        + DeckState<Card = SchnapsenCard>
        + ActiveMarriageState<Suit = Suit>,
{
    type Card = SchnapsenCard;
    type Move = SchnapsenMove<SchnapsenCard>;
    type PlayMoveResult = TrickPlayResult;
    type Error = SchnapsenError<SchnapsenCard, Self::Move>;
    type Score = <SchnapsenCard as Card>::Score;

    #[allow(unused_variables)]
    fn start(state: &mut S, dealer: usize) {
        unimplemented!("Game cannot be started at this level.");
    }

    #[allow(unused_variables)]
    fn get_player_score(state: &S, player: usize) -> Self::Score {
        unimplemented!("No player score available at this level.")
    }

    fn get_legal_moves(state: &S, player: usize) -> Vec<Self::Move> {
        match state.get_current_player_idx() {
            Some(current_player) => {
                if player != current_player {
                    return Vec::new();
                }
            }
            None => return Vec::new(),
        }

        let player_hand = state.get_players()[player].get_hand();
        if let Some(suit) = ActiveMarriageState::get_active_marriage(state) {
            // Played a marriage, must be followed by either Q or K
            return player_hand
                .iter()
                .filter(|card| card.get_suit() == suit)
                .filter(|card| {
                    *card.get_rank() == SchnapsenValue::King
                        || *card.get_rank() == SchnapsenValue::Queen
                })
                .map(|card| SchnapsenMove::Card(*card))
                .collect();
        }

        let first_to_move = state.get_trick_cards().len() == 0;

        let mut moves = Vec::new();
        let any_suit = if let Some(suit) = state.get_trick_cards().first().map(|card| card.suit) {
            player_hand.iter().find(|card| card.suit == suit).is_none()
        } else {
            true
        };
        for card in player_hand {
            if first_to_move || !state.is_closed() || any_suit {
                moves.push(SchnapsenMove::Card(*card));
            } else if state.get_trick_cards()[0].suit == card.suit {
                moves.push(SchnapsenMove::Card(*card));
            }

            if first_to_move {
                if card.rank == SchnapsenValue::Queen {
                    if !state.get_players()[player]
                        .get_marriages()
                        .contains(&card.suit)
                        && player_hand
                            .iter()
                            .find(|c| c.suit == card.suit && c.rank == SchnapsenValue::King)
                            .is_some()
                    {
                        moves.push(SchnapsenMove::Marriage(card.suit));
                    }
                }

                if state.get_deck().len() > 2
                    && card.rank == SchnapsenValue::Jack
                    && &card.suit == state.get_trump_suit()
                {
                    moves.push(SchnapsenMove::TrumpSwap);
                }
            }
        }

        if first_to_move && state.get_deck().len() > 2 && !state.is_closed() {
            moves.push(SchnapsenMove::CloseStock);
        }

        moves
    }

    fn play_move(
        state: &mut S,
        player: usize,
        r#move: Self::Move,
    ) -> Result<Self::PlayMoveResult, Self::Error> {
        if !Self::validate_move(state, player, &r#move) {
            return Err(Self::Error::from(r#move));
        }

        let result = match r#move {
            SchnapsenMove::Card(card) => {
                PlayerState::remove_card(state.get_mut_current_player().unwrap(), &card);
                TrickState::play_card(state, card);
                ActiveMarriageState::reset_active_marriage(state);

                if TrickState::get_trick_cards(state).len() != GameState::get_player_count(state) {
                    Self::next_player(state);
                    TrickPlayResult::Continue
                } else {
                    TrickPlayResult::Over(Self::end_trick(state))
                }
            }
            SchnapsenMove::Marriage(suit) => {
                DeclaredMarriageState::add_marriage(state.get_mut_current_player().unwrap(), suit);
                ActiveMarriageState::set_active_marriage(state, suit);
                TrickPlayResult::Marriage
            }
            SchnapsenMove::TrumpSwap => {
                let suit = TrumpState::get_trump_suit(state).clone();
                let card = SchnapsenCard::new(suit, SchnapsenValue::Jack);

                PlayerState::remove_card(state.get_mut_current_player().unwrap(), &card);
                let card = TrumpState::swap_trump_card(state, card).unwrap();
                PlayerState::add_card_to_hand(state.get_mut_current_player().unwrap(), card);

                TrickPlayResult::Continue
            }
            SchnapsenMove::CloseStock => {
                TrumpState::update_is_closed(state, true);
                TrickPlayResult::Continue
            }
        };

        Ok(result)
    }
}
