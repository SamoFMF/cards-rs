use crate::common::card::{SchnapsenCard, SchnapsenValue};
use crate::common::error::SchnapsenError;
use crate::common::r#move::SchnapsenMove;
use crate::common::utils::eval_marriage;
use crate::hand::HandId;
use crate::hand::context::HandContext;
use crate::hand::event::HandEvent;
use crate::hand::result::{HandOutcome, HandPlayResult, HandStartResult};
use crate::hand::utils::derive_hand_seed;
use crate::state::SchnapsenClosedStock;
use crate::trick::SchnapsenTrickLogic;
use cards_game::card::Card;
use cards_game::card::common::{CommonCard, Suit};
use cards_game::rules::GameRules;
use cards_game::state::HandState;
use cards_game::state::common::{
    ActiveMarriageState, CapturedCardsState, CloseStockState, DeckState, DeclaredMarriageState,
    TrickState, TrumpState,
};
use cards_game::state::event::ApplyEvent;
use cards_game::state::game::GameState;
use cards_game::state::player::PlayerState;
use cards_game::utils::get_next_player;

const WIN_CONDITION: u8 = 66;
const DOUBLE_POINTS: u8 = 33;

pub struct SchnapsenHandRules;

impl SchnapsenHandRules {
    fn is_hand_over<P, S>(state: &S) -> bool
    where
        P: PlayerState<Card = SchnapsenCard>,
        S: GameState<Player = P>,
    {
        state
            .get_players()
            .iter()
            .all(|player| player.get_hand().is_empty())
    }

    fn calculate_points_for_winner<P, S>(winner: usize, state: &S) -> u8
    where
        P: PlayerState<Card = SchnapsenCard>,
        S: GameState<Player = P>,
    {
        let opponent = get_next_player(winner, state.get_player_count());
        let opponent_points = state.get_players()[opponent].get_points();

        Self::calculate_points(opponent_points)
    }

    fn calculate_points(opponent_points: u8) -> u8 {
        if opponent_points == 0 {
            3
        } else if opponent_points < DOUBLE_POINTS {
            2
        } else {
            1
        }
    }

    fn calculate_closed_stock_points(opponent_points: u8) -> u8 {
        if opponent_points == 0 { 3 } else { 2 }
    }

    fn draw_cards<C, S>(mut player: usize, cnt: usize, state: &S) -> Vec<(usize, Vec<C>)>
    where
        C: Card + Copy,
        S: GameState + DeckState<Card = C> + TrumpState<Card = C>,
    {
        let player_count = state.get_player_count();
        let deck_size = state.get_deck().len();

        assert!(deck_size + 1 >= player_count * cnt);

        let to_skip = if player_count * cnt > deck_size {
            0
        } else {
            deck_size - player_count * cnt
        };
        let mut to_draw = state
            .get_deck()
            .iter()
            .skip(to_skip)
            .copied()
            .collect::<Vec<_>>();

        let mut drawn_cards = Vec::with_capacity(player_count);
        for _ in 0..player_count {
            let cards = (0..cnt)
                .into_iter()
                .map(|_| {
                    to_draw
                        .pop()
                        .unwrap_or_else(|| *state.get_trump_card().unwrap())
                })
                .collect();

            drawn_cards.push((player, cards));
            player = get_next_player(player, player_count);
        }

        drawn_cards
    }
}

impl<P, S> GameRules<S> for SchnapsenHandRules
where
    P: PlayerState<Card = SchnapsenCard>
        + CapturedCardsState<Card = SchnapsenCard>
        + DeclaredMarriageState<Suit = <SchnapsenCard as CommonCard>::Suit>,
    S: GameState<Player = P>
        + HandState<HandId = HandId>
        + TrickState<Card = SchnapsenCard>
        + TrumpState<Card = SchnapsenCard, Player = P>
        + DeckState<Card = SchnapsenCard>
        + ActiveMarriageState<Suit = Suit>
        + CloseStockState<Card = SchnapsenCard, ClosedStockState = SchnapsenClosedStock>
        + ApplyEvent<HandEvent<SchnapsenCard>>,
{
    type Card = SchnapsenCard;
    type Move = SchnapsenMove<SchnapsenCard>;
    type StartResult = HandStartResult<SchnapsenCard>;
    type PlayMoveResult = HandPlayResult<SchnapsenCard>;
    type Error = SchnapsenError<SchnapsenCard, Self::Move>;
    type Score = <SchnapsenCard as Card>::Score;
    type Context = HandContext;

    fn start(state: &mut S, ctx: Self::Context) -> Self::StartResult {
        let Self::Context { dealer, rng_seed } = ctx;

        let leader = get_next_player(dealer, state.get_player_count());
        let rng_seed = derive_hand_seed(rng_seed, state.get_id());

        // Shuffle deck
        let shuffle_event = HandEvent::DeckShuffled { seed: rng_seed };
        state.apply_event(&shuffle_event);

        // Get trump card
        let trump_card = Self::draw_cards(0, 1, state)[0].1[0];
        let trump_event = HandEvent::TrumpCardSet(trump_card);
        state.apply_event(&trump_event);

        // Deal 5 cards to each player
        let hands = Self::draw_cards(leader, 5, state);
        let deal_event = HandEvent::CardsDealt {
            deals: hands.clone(),
        };
        state.apply_event(&deal_event);

        // Set leader as current player
        let player_event = HandEvent::PlayerToMove(leader);
        state.apply_event(&player_event);

        let events = vec![shuffle_event, trump_event, deal_event, player_event];

        HandStartResult {
            outcome: (),
            events,
        }
    }

    fn get_player_score(state: &S, player: usize) -> Self::Score {
        // todo: simply player.get_score
        let player = &GameState::get_players(state)[player];
        let mut score = CapturedCardsState::get_captured_cards(player)
            .iter()
            .map(|card| card.get_score())
            .sum();

        if score > 0 {
            let trump_suit = TrumpState::get_trump_suit(state);
            score += DeclaredMarriageState::get_marriages(player)
                .iter()
                .map(|suit| if suit == trump_suit { 40 } else { 20 })
                .sum::<Self::Score>();
        }

        score
    }

    fn get_legal_moves(state: &S, player: usize) -> Vec<Self::Move> {
        match state.get_current_player_idx() {
            Some(current_player) if player == current_player => {}
            _ => return Vec::new(),
        }

        if let Some(suit) = state.get_active_marriage() {
            // Active marriage, must play either Q or K of matching suit
            return state.get_players()[player]
                .get_hand()
                .into_iter()
                .filter(|card| card.get_suit() == suit)
                .filter(|card| {
                    *card.get_rank() == SchnapsenValue::King
                        || *card.get_rank() == SchnapsenValue::Queen
                })
                .map(|card| SchnapsenMove::Card(*card))
                .collect();
        }

        let mut moves = SchnapsenTrickLogic::get_legal_moves(player, state)
            .into_iter()
            .map(|card| SchnapsenMove::Card(card))
            .collect::<Vec<_>>();

        if state.get_trick_cards().is_empty() {
            let player_hand = state.get_players()[player].get_hand();

            // Check marriage
            player_hand.into_iter().for_each(|card| {
                if card.rank == SchnapsenValue::Queen
                    && player_hand.contains(&SchnapsenCard::new(card.suit, SchnapsenValue::King))
                {
                    moves.push(SchnapsenMove::Marriage(card.suit));
                }
            });

            if !state.is_closed() {
                // Check trump swap
                if let Some(trump) = state.get_trump_card()
                    && player_hand.contains(&SchnapsenCard::new(trump.suit, SchnapsenValue::Jack))
                {
                    moves.push(SchnapsenMove::TrumpSwap);
                }

                moves.push(SchnapsenMove::CloseStock);
            }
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

        match r#move {
            SchnapsenMove::Card(card) => {
                let mut events = vec![HandEvent::CardPlayed { player, card }];
                state.apply_event(&events[0]);

                if state.get_active_marriage().is_some() {
                    let reset_marriage_event = HandEvent::ResetActiveMarriage;
                    state.apply_event(&reset_marriage_event);
                    events.push(reset_marriage_event);
                }

                let outcome = match SchnapsenTrickLogic::get_winner(state) {
                    Some(winner) => {
                        let points_prev = state.get_players()[winner].get_points();
                        let points = SchnapsenTrickLogic::calculate_score(state.get_trick_cards());

                        let trick_ended_event = HandEvent::TrickEnded { winner, points };
                        state.apply_event(&trick_ended_event);
                        events.push(trick_ended_event);

                        if points_prev == 0 {
                            let marriages: Vec<_> = state.get_players()[winner]
                                .get_marriages()
                                .iter()
                                .copied()
                                .collect();
                            for marriage in marriages {
                                let trump_suit = state.get_trump_suit();
                                let marriage_points = eval_marriage(&marriage, trump_suit);

                                let marriage_event = HandEvent::MarriagePointsAwarded {
                                    player: winner,
                                    suit: marriage,
                                    points: marriage_points,
                                };
                                state.apply_event(&marriage_event);
                                events.push(marriage_event);
                            }
                        }

                        let points = state.get_players()[winner].get_points();
                        if points >= WIN_CONDITION {
                            let points = match state.get_closed_state() {
                                Some(closed_stock) => {
                                    if winner == closed_stock.player {
                                        Self::calculate_points(closed_stock.opponent_points)
                                    } else {
                                        Self::calculate_closed_stock_points(
                                            closed_stock.opponent_points,
                                        )
                                    }
                                }
                                None => Self::calculate_points_for_winner(winner, state),
                            };

                            let hand_ended_event = HandEvent::Ended { winner, points };
                            state.apply_event(&hand_ended_event);
                            events.push(hand_ended_event);

                            HandOutcome::Over { winner, points }
                        } else if Self::is_hand_over(state) {
                            let (winner, points) = match state.get_closed_state() {
                                Some(closed_stock) => {
                                    let winner = get_next_player(
                                        closed_stock.player,
                                        state.get_player_count(),
                                    );

                                    let points = Self::calculate_closed_stock_points(
                                        closed_stock.opponent_points,
                                    );

                                    (winner, points)
                                }
                                None => (winner, Self::calculate_points_for_winner(winner, state)),
                            };

                            let hand_ended_event = HandEvent::Ended { winner, points };
                            state.apply_event(&hand_ended_event);
                            events.push(hand_ended_event);

                            HandOutcome::Over { winner, points }
                        } else {
                            let player_event = HandEvent::PlayerToMove(winner);
                            state.apply_event(&player_event);

                            if !state.get_deck().is_empty() && !state.is_closed() {
                                let deals = Self::draw_cards(winner, 1, state);
                                let cards_dealt_event = HandEvent::CardsDealt {
                                    deals: deals.clone(),
                                };
                                state.apply_event(&cards_dealt_event);
                                events.push(cards_dealt_event);
                            }

                            events.push(player_event);

                            HandOutcome::InProgress
                        }
                    }
                    None => {
                        let next_player = get_next_player(player, state.get_player_count());
                        let event = HandEvent::PlayerToMove(next_player);
                        state.apply_event(&event);
                        events.push(event);

                        HandOutcome::InProgress
                    }
                };

                Ok(HandPlayResult { outcome, events })
            }
            SchnapsenMove::Marriage(suit) => {
                let trump_suit = *state.get_trump_suit();
                let mut events = vec![HandEvent::MarriageDeclared { player, suit }];
                state.apply_event(&events[0]);

                if state.get_mut_current_player().unwrap().get_points() > 0 {
                    let points = eval_marriage(&suit, &trump_suit);
                    let event = HandEvent::MarriagePointsAwarded {
                        player,
                        suit,
                        points,
                    };
                    state.apply_event(&event);
                    events.push(event);
                }

                // todo: same as when card is played
                let points = state.get_mut_current_player().unwrap().get_points();
                let outcome = if points >= WIN_CONDITION {
                    state.set_current_player_idx(None);
                    let event = HandEvent::Ended {
                        winner: player,
                        points,
                    };
                    state.apply_event(&event);
                    events.push(event);

                    HandOutcome::Over {
                        winner: player,
                        points: 0,
                    } // todo: points
                } else {
                    HandOutcome::InProgress
                };

                Ok(HandPlayResult { outcome, events })
            }
            SchnapsenMove::TrumpSwap => {
                let suit = *TrumpState::get_trump_suit(state);
                let card = SchnapsenCard::new(suit, SchnapsenValue::Jack);

                let event = HandEvent::SwappedTrump { player, card };
                state.apply_event(&event);

                Ok(HandPlayResult {
                    outcome: HandOutcome::InProgress,
                    events: vec![event],
                })
            }
            SchnapsenMove::CloseStock => {
                let opponent = get_next_player(player, state.get_player_count());
                let event = HandEvent::ClosedStock(SchnapsenClosedStock {
                    player,
                    opponent_points: Self::get_player_score(state, opponent),
                });
                state.apply_event(&event);

                Ok(HandPlayResult {
                    outcome: HandOutcome::InProgress,
                    events: vec![event],
                })
            }
        }
    }
}
