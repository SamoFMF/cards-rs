use crate::common::card::SchnapsenCard;
use crate::common::error::SchnapsenError;
use crate::common::r#move::SchnapsenMove;
use crate::hand::HandId;
use crate::hand::context::HandContext;
use crate::hand::result::{HandOutcome, HandPlayResult};
use crate::hand::rules::SchnapsenHandRules;
use crate::round::context::RoundContext;
use crate::round::event::RoundEvent;
use crate::round::result::{RoundOutcome, RoundPlayResult, RoundStartResult};
use crate::state::SchnapsenClosedStock;
use cards_game::card::common::{CommonCard, Suit};
use cards_game::rules::GameRules;
use cards_game::state::common::{
    ActiveMarriageState, CapturedCardsState, CloseStockState, DeckState, DeclaredMarriageState,
    PointsState, RoundState, TrickState, TrumpState,
};
use cards_game::state::game::GameState;
use cards_game::state::player::PlayerState;
use cards_game::state::{HandState, RngState};

const WIN_CONDITION: u8 = 7;

pub struct SchnapsenRoundRules;

impl<P, S> GameRules<S> for SchnapsenRoundRules
where
    P: PlayerState<Card = SchnapsenCard>
        + CapturedCardsState<Card = SchnapsenCard>
        + DeclaredMarriageState<Suit = <SchnapsenCard as CommonCard>::Suit>,
    S: GameState + RoundState + PointsState<Points = u8> + RngState,
    <S as RoundState>::Hand: GameState<Player = P>
        + HandState<HandId = HandId>
        + TrickState<Card = SchnapsenCard>
        + TrumpState<Card = SchnapsenCard, Player = P>
        + DeckState<Card = SchnapsenCard>
        + ActiveMarriageState<Suit = Suit>
        + CloseStockState<Card = SchnapsenCard, ClosedStockState = SchnapsenClosedStock>,
{
    type Card = SchnapsenCard;
    type Move = SchnapsenMove<SchnapsenCard>;
    type StartResult = RoundStartResult<SchnapsenCard>;
    type PlayMoveResult = RoundPlayResult<SchnapsenCard>;
    type Error = SchnapsenError<SchnapsenCard, Self::Move>;
    type Score = <S as PointsState>::Points;
    type Context = RoundContext;

    fn start(state: &mut S, ctx: Self::Context) -> Self::StartResult {
        // todo: does this belong here? Or 1 layer higher?
        let mut events = vec![
            RoundEvent::Started { round: ctx.id }.into(),
            RoundEvent::HandCreated.into(),
        ];

        // Apply `RoundEvent::HandCreated`
        state.new_hand();

        let ctx = HandContext {
            dealer: state.get_dealer(),
            rng_seed: state.get_seed(),
        };
        let start_events = SchnapsenHandRules::start(state.get_mut_hand(), ctx).events;

        events.extend(start_events);

        RoundStartResult {
            outcome: (),
            events,
        }
    }

    fn get_player_score(state: &S, player: usize) -> Self::Score {
        state.get_points(player)
    }

    fn get_legal_moves(state: &S, player: usize) -> Vec<Self::Move> {
        SchnapsenHandRules::get_legal_moves(state.get_hand(), player)
    }

    fn play_move(
        state: &mut S,
        player: usize,
        r#move: Self::Move,
    ) -> Result<Self::PlayMoveResult, Self::Error> {
        let HandPlayResult {
            outcome,
            mut events,
        } = SchnapsenHandRules::play_move(state.get_mut_hand(), player, r#move)?;

        let outcome = match outcome {
            HandOutcome::InProgress => RoundOutcome::InProgress,
            HandOutcome::Over { winner, points } => {
                state.add_points(winner, points);

                events.push(
                    RoundEvent::HandPointsAwarded {
                        player: winner,
                        points,
                    }
                    .into(),
                );

                // Apply `RoundEvent::HandPointsAwarded`
                let points = state.get_points(winner);

                if points >= WIN_CONDITION {
                    events.push(RoundEvent::Ended { winner }.into());

                    RoundOutcome::Over { winner }
                } else {
                    events.push(RoundEvent::HandCreated.into());

                    // Apply `RoundEvent::HandCreated`
                    state.new_hand();

                    // todo: next dealer
                    let ctx = HandContext {
                        dealer: state.get_dealer(),
                        rng_seed: state.get_seed(),
                    };
                    let hand_events = SchnapsenHandRules::start(state.get_mut_hand(), ctx).events;
                    events.extend(hand_events);

                    RoundOutcome::InProgress
                }
            }
        };

        Ok(RoundPlayResult { outcome, events })
    }
}
