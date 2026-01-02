use crate::common::card::{SchnapsenCard, SchnapsenValue};
use crate::common::error::SchnapsenError;
use crate::common::event::GameEvent;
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
use cards_game::state::game::GameState;
use cards_game::state::player::PlayerState;
use cards_game::utils::get_next_player;
use rand::SeedableRng;
use rand::rngs::StdRng;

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
        + CloseStockState<Card = SchnapsenCard, ClosedStockState = SchnapsenClosedStock>,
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

        let start_event = HandEvent::Started { leader };
        let shuffle_event = GameEvent::DeckShuffled { seed: rng_seed };

        // Apply `HandEvent::Started`
        // Set leader
        state.set_current_player_idx(Some(leader));

        // Apply `GameEvent::DeckShuffled`
        let mut rng = StdRng::seed_from_u64(rng_seed);
        state.shuffle(&mut rng);

        // Get trump card
        let trump_card = Self::draw_cards(0, 1, state)[0].1[0];
        let trump_event = HandEvent::TrumpCardSet(trump_card);

        // Apply `HandEvent::TrumpCardSet`
        state.draw_card().unwrap();
        state.swap_trump_card(trump_card);

        // Deal 5 cards to each player
        let hands = Self::draw_cards(leader, 5, state);
        let deal_event = GameEvent::CardsDealt {
            deals: hands.clone(),
        };

        // Apply `HandEvent::CardsDealt`
        for (player, cards) in hands {
            state.draw_cards(cards.len());
            state.get_mut_players()[player].add_cards_to_hand(cards);
        }

        let events = vec![
            start_event.into(),
            shuffle_event,
            trump_event.into(),
            deal_event,
        ];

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
                let mut events = vec![HandEvent::CardPlayed { player, card }.into()];

                // Apply `HandEvent::CardPlayed`
                state.get_mut_current_player().unwrap().remove_card(&card);
                state.play_card(card);

                if state.get_active_marriage().is_some() {
                    events.push(HandEvent::ResetActiveMarriage.into());

                    // Apply `HandEvent::ResetActiveMarriage`
                    state.reset_active_marriage();
                }

                let outcome = match SchnapsenTrickLogic::get_winner(state) {
                    Some(winner) => {
                        let points_prev = state.get_players()[winner].get_points();
                        let points = SchnapsenTrickLogic::calculate_score(state.get_trick_cards());
                        events.push(HandEvent::TrickEnded { winner, points }.into());

                        // Apply `HandEvent::TrickEnded`
                        let trick = state.clear_trick();
                        state.get_mut_players()[winner].add_points(points);
                        state.get_mut_players()[winner].add_captured_cards(trick);

                        if points_prev == 0 {
                            let marriages: Vec<_> = state.get_players()[winner]
                                .get_marriages()
                                .iter()
                                .copied()
                                .collect();
                            for marriage in marriages {
                                let trump_suit = state.get_trump_suit();
                                let marriage_points = eval_marriage(&marriage, trump_suit);
                                events.push(
                                    HandEvent::MarriagePointsAwarded {
                                        player: winner,
                                        suit: marriage,
                                        points: marriage_points,
                                    }
                                    .into(),
                                );

                                // Apply `HandEvent::MarriagePointsAwarded`
                                state.get_mut_players()[winner].add_points(marriage_points);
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

                            events.push(HandEvent::Ended { winner, points }.into());

                            // Apply `HandEvent::Ended`
                            state.set_current_player_idx(None);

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

                            events.push(HandEvent::Ended { winner, points }.into());

                            // Apply `HandEvent::Ended`
                            state.set_current_player_idx(None);

                            HandOutcome::Over { winner, points }
                        } else {
                            let player_event = GameEvent::PlayerToMove(winner);

                            // Apply `GameEvent::PlayerToMove`
                            state.set_current_player_idx(Some(winner));

                            if !state.get_deck().is_empty() && !state.is_closed() {
                                let deals = Self::draw_cards(winner, 1, state);

                                events.push(GameEvent::CardsDealt {
                                    deals: deals.clone(),
                                });

                                // Apply `GameEvent::CardsDealt`
                                for (player, cards) in deals {
                                    let draw_count = if state.get_deck().len() < cards.len() {
                                        state.take_trump_card();
                                        cards.len() - state.get_deck().len()
                                    } else {
                                        cards.len()
                                    };
                                    state.draw_cards(draw_count);
                                    state.get_mut_players()[player].add_cards_to_hand(cards);
                                }
                            }

                            events.push(player_event);

                            HandOutcome::InProgress
                        }
                    }
                    None => {
                        let next_player = get_next_player(player, state.get_player_count());
                        events.push(GameEvent::PlayerToMove(next_player));

                        // Apply `GameEvent::PlayerToMove`
                        state.set_current_player_idx(Some(next_player));

                        HandOutcome::InProgress
                    }
                };

                Ok(HandPlayResult { outcome, events })
            }
            SchnapsenMove::Marriage(suit) => {
                let trump_suit = *state.get_trump_suit();
                let mut events = vec![HandEvent::MarriageDeclared { player, suit }.into()];

                // Apply `HandEvent::MarriageDeclared`
                state.set_active_marriage(suit);

                let cur_player = state.get_mut_current_player().unwrap();
                cur_player.add_marriage(suit);

                if cur_player.get_points() > 0 {
                    let points = eval_marriage(&suit, &trump_suit);
                    events.push(
                        HandEvent::MarriagePointsAwarded {
                            player,
                            suit,
                            points,
                        }
                        .into(),
                    );

                    // Apply `HandEvent::MarriagePointsAwarded`
                    cur_player.add_points(points);
                }

                // todo: same as when card is played
                let points = cur_player.get_points();
                let outcome = if points >= WIN_CONDITION {
                    state.set_current_player_idx(None);
                    events.push(
                        HandEvent::Ended {
                            winner: player,
                            points,
                        }
                        .into(),
                    );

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

                state.get_mut_current_player().unwrap().remove_card(&card);
                let trump_card = state.swap_trump_card(card).unwrap();
                state
                    .get_mut_current_player()
                    .unwrap()
                    .add_card_to_hand(trump_card);

                let events = vec![
                    HandEvent::SwappedTrump {
                        player,
                        trump: card,
                    }
                    .into(),
                ];

                Ok(HandPlayResult {
                    outcome: HandOutcome::InProgress,
                    events,
                })
            }
            SchnapsenMove::CloseStock => {
                let opponent = get_next_player(player, state.get_player_count());
                let close_state = SchnapsenClosedStock {
                    player,
                    opponent_points: Self::get_player_score(state, opponent),
                };
                state.close_stock(close_state);

                let events = vec![
                    HandEvent::ClosedStock {
                        player,
                        close_state,
                    }
                    .into(),
                ];
                Ok(HandPlayResult {
                    outcome: HandOutcome::InProgress,
                    events,
                })
            }
        }
    }
}
