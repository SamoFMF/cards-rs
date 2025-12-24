use crate::common::card::{SchnapsenCard, SchnapsenValue};
use crate::common::error::SchnapsenError;
use crate::common::event::GameEvent;
use crate::common::r#move::SchnapsenMove;
use crate::common::utils::eval_marriage;
use crate::hand::context::HandContext;
use crate::hand::event::HandEvent;
use crate::hand::result::{HandOutcome, HandPlayResult, HandStartResult};
use crate::state::SchnapsenClosedStock;
use crate::trick::context::TrickContext;
use crate::trick::r#move::TrickMove;
use crate::trick::result::{TrickOutcome, TrickPlayResult};
use crate::trick::rules::SchnapsenTrickRules;
use cards_game::card::Card;
use cards_game::card::common::{CommonCard, Suit};
use cards_game::rules::GameRules;
use cards_game::state::common::{
    ActiveMarriageState, CapturedCardsState, CloseStockState, DeckState, DeclaredMarriageState,
    TrickState, TrumpState,
};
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
}

impl<P, S> GameRules<S> for SchnapsenHandRules
where
    P: PlayerState<Card = SchnapsenCard>
        + CapturedCardsState<Card = SchnapsenCard>
        + DeclaredMarriageState<Suit = <SchnapsenCard as CommonCard>::Suit>,
    S: GameState<Player = P>
        + TrickState<Card = SchnapsenCard, Player = P>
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

        // todo: reset hand state

        state.shuffle(rng_seed);
        let num_players = state.get_player_count();

        // Deal 5 cards to each player
        let mut hands = Vec::with_capacity(num_players);
        for i in 0..num_players {
            let player = (dealer + i + 1) % num_players;
            let cards = state.draw_cards(5);
            state.get_mut_players()[player].add_cards_to_hand(cards.clone());
            hands.push((player, cards));
        }

        // Set trump card
        let trump_card = state.draw_card().unwrap();
        state.swap_trump_card(trump_card);

        // Set current player
        let leader = (dealer + 1) % num_players;
        state.set_current_player_idx(Some(leader));

        let mut events = vec![
            HandEvent::Started {
                dealer,
                leader,
                trump: trump_card,
                rng_seed,
            }
            .into(),
            GameEvent::CardsDealt { deals: hands },
        ];

        let ctx = TrickContext { leader };
        let trick_events = SchnapsenTrickRules::start(state, ctx).events;
        events.extend(trick_events);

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

        let mut moves = SchnapsenTrickRules::get_legal_moves(state, player)
            .into_iter()
            .map(|TrickMove(card)| SchnapsenMove::Card(card))
            .collect::<Vec<_>>();

        if state.get_trick_cards().is_empty() && state.get_active_marriage().is_none() {
            let player_hand = state.get_players()[player].get_hand();

            // Check marriage
            let active_marriage = state.get_active_marriage().is_some();
            player_hand.into_iter().for_each(|card| {
                if card.rank == SchnapsenValue::Queen
                    && !active_marriage
                    && player_hand.contains(&SchnapsenCard::new(card.suit, SchnapsenValue::King))
                {
                    moves.push(SchnapsenMove::Marriage(card.suit));
                } else if card.rank == SchnapsenValue::Jack
                    && let Some(trump) = state.get_trump_card()
                    && card.suit == trump.suit
                {
                    moves.push(SchnapsenMove::TrumpSwap);
                }
            });

            if !state.is_closed() {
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
                let TrickPlayResult {
                    outcome,
                    mut events,
                } = SchnapsenTrickRules::play_move(state, player, TrickMove(card)).unwrap(); // todo: unwrap ? is it actually safe to unwrap? Since move is legal? Probably still best to map err?

                let outcome = match outcome {
                    TrickOutcome::InProgress => HandOutcome::InProgress,
                    TrickOutcome::Over {
                        winner,
                        trick,
                        mut points,
                    } => {
                        state.get_mut_players()[winner].add_captured_cards(trick);

                        let player = &state.get_players()[winner];
                        if player.get_points() == 0 && !player.get_marriages().is_empty() {
                            let trump_suit = state.get_trump_suit();
                            for marriage in player.get_marriages() {
                                let marriage_points = eval_marriage(marriage, trump_suit);
                                points += eval_marriage(marriage, trump_suit);
                                events.push(
                                    HandEvent::MarriagePointsAwarded {
                                        player: winner,
                                        suit: *marriage,
                                        points: marriage_points,
                                    }
                                    .into(),
                                );
                            }
                        }

                        state.get_mut_players()[winner].add_points(points);
                        let points = Self::get_player_score(state, winner);

                        if points >= WIN_CONDITION {
                            state.set_current_player_idx(None);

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

                            HandOutcome::Over { winner, points } // todo: points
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

                            state.set_current_player_idx(None);
                            events.push(HandEvent::Ended { winner, points }.into());

                            HandOutcome::Over { winner, points: 0 } // todo: points
                        } else {
                            let ctx = TrickContext { leader: winner };
                            let start_trick_events = SchnapsenTrickRules::start(state, ctx).events;

                            if !state.get_deck().is_empty() && !state.is_closed() {
                                let player_count = state.get_player_count();
                                let mut drawn_cards = Vec::with_capacity(player_count);
                                for _ in 0..player_count {
                                    let card = state.draw_card().or_else(|| state.take_trump_card()).expect("safe: either deck is not empty or trump card is not `None`");
                                    state.get_mut_current_player().expect("safe: current player starts as `winner` and is changed to next each iteration")
                                        .add_card_to_hand(card);

                                    drawn_cards.push((
                                        state.get_current_player_idx().unwrap(),
                                        vec![card],
                                    ));
                                    SchnapsenHandRules::next_player(state);
                                }

                                events.push(GameEvent::CardsDealt { deals: drawn_cards });
                            }

                            events.extend(start_trick_events);

                            HandOutcome::InProgress
                        }
                    }
                };

                Ok(HandPlayResult { outcome, events })
            }
            SchnapsenMove::Marriage(suit) => {
                state.set_active_marriage(suit);
                let trump_suit = *state.get_trump_suit();

                let cur_player = state.get_mut_current_player().unwrap();
                cur_player.add_marriage(suit);

                let mut events = vec![HandEvent::MarriageDeclared { player, suit }.into()];

                if cur_player.get_points() > 0 {
                    let points = eval_marriage(&suit, &trump_suit);
                    cur_player.add_points(points);
                    events.push(
                        HandEvent::MarriagePointsAwarded {
                            player,
                            suit,
                            points,
                        }
                        .into(),
                    );
                }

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
