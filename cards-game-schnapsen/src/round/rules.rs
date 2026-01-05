use crate::common::card::SchnapsenCard;
use crate::common::error::SchnapsenError;
use crate::common::r#move::SchnapsenMove;
use crate::hand::HandId;
use crate::hand::context::HandContext;
use crate::hand::event::HandEvent;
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
use cards_game::state::event::ApplyEvent;
use cards_game::state::game::GameState;
use cards_game::state::player::PlayerState;
use cards_game::state::{HandState, RngState};
use cards_game::utils::get_next_player;

const WIN_CONDITION: u8 = 7;

pub struct SchnapsenRoundRules;

impl<P, S> GameRules<S> for SchnapsenRoundRules
where
    P: PlayerState<Card = SchnapsenCard>
        + CapturedCardsState<Card = SchnapsenCard>
        + DeclaredMarriageState<Suit = <SchnapsenCard as CommonCard>::Suit>,
    S: GameState + RoundState + PointsState<Points = u8> + RngState + ApplyEvent<RoundEvent>,
    <S as RoundState>::Hand: GameState<Player = P>
        + ApplyEvent<HandEvent<SchnapsenCard>>
        + HandState<HandId = HandId>
        + TrickState<Card = SchnapsenCard>
        + TrumpState<Card = SchnapsenCard, Player = P>
        + DeckState<Card = SchnapsenCard>
        + ActiveMarriageState<Suit = Suit>
        + CloseStockState<ClosedStockState = SchnapsenClosedStock>,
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
        let round_started_event = RoundEvent::Started { round: ctx.id };
        let hand_created_event = RoundEvent::HandCreated;
        state.apply_event(&round_started_event);
        state.apply_event(&hand_created_event);
        let mut events = vec![round_started_event.into(), hand_created_event.into()];

        let ctx = HandContext {
            dealer: state.get_dealer(),
            rng_seed: state.get_seed(),
        };
        let start_events = SchnapsenHandRules::start(state.get_mut_hand(), ctx)
            .events
            .into_iter()
            .map(|event| event.into());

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
        let HandPlayResult { outcome, events } =
            SchnapsenHandRules::play_move(state.get_mut_hand(), player, r#move)?;
        let mut events: Vec<_> = events.into_iter().map(|event| event.into()).collect();

        let outcome = match outcome {
            HandOutcome::InProgress => RoundOutcome::InProgress,
            HandOutcome::Over { winner, points } => {
                let event = RoundEvent::HandPointsAwarded {
                    player: winner,
                    points,
                };
                state.apply_event(&event);
                events.push(event.into());

                if state.get_points(winner) >= WIN_CONDITION {
                    let event = RoundEvent::Ended { winner };
                    state.apply_event(&event);
                    events.push(event.into());

                    RoundOutcome::Over { winner }
                } else {
                    let hand_created_event = RoundEvent::HandCreated;
                    state.apply_event(&hand_created_event);
                    events.push(hand_created_event.into());

                    let dealer = get_next_player(state.get_dealer(), state.get_player_count());
                    let next_dealer_event = RoundEvent::NextDealer(dealer);
                    state.apply_event(&next_dealer_event);
                    events.push(next_dealer_event.into());

                    let ctx = HandContext {
                        dealer,
                        rng_seed: state.get_seed(),
                    };
                    let hand_events = SchnapsenHandRules::start(state.get_mut_hand(), ctx)
                        .events
                        .into_iter()
                        .map(|event| event.into());
                    events.extend(hand_events);

                    RoundOutcome::InProgress
                }
            }
        };

        Ok(RoundPlayResult { outcome, events })
    }
}
