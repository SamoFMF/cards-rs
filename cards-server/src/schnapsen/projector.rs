use crate::schnapsen::event::SchnapsenViewEvent;
use cards_core::PlayerId;
use cards_core::audience::{Audience, TargetedEvent};
use cards_game::projector::EventProjector;
use cards_game_schnapsen::common::card::SchnapsenCard;
use cards_game_schnapsen::common::event::GameEvent;
use cards_game_schnapsen::hand::event::HandEvent;
use cards_game_schnapsen::round::event::RoundEvent;

pub struct SchnapsenViewProjector<'a> {
    players: &'a [PlayerId],
}

impl<'a> SchnapsenViewProjector<'a> {
    pub fn new(players: &'a [PlayerId]) -> SchnapsenViewProjector<'a> {
        Self { players }
    }

    fn project_event(
        &self,
        event: &GameEvent<SchnapsenCard>,
    ) -> Vec<TargetedEvent<SchnapsenViewEvent<SchnapsenCard>>> {
        match event {
            GameEvent::Hand(event) => self.project_hand_event(event),
            GameEvent::Round(event) => vec![self.project_round_event(event)],
        }
    }

    fn project_hand_event(
        &self,
        event: &HandEvent<SchnapsenCard>,
    ) -> Vec<TargetedEvent<SchnapsenViewEvent<SchnapsenCard>>> {
        match event {
            HandEvent::TrumpCardSet(trump_card) => vec![TargetedEvent {
                audience: Audience::Everyone,
                event: SchnapsenViewEvent::TrumpSet(*trump_card),
            }],
            HandEvent::DeckShuffled { .. } => vec![],
            HandEvent::CardsDealt { deals } => self.project_dealt_cards(deals),
            HandEvent::PlayerToMove(player) => {
                vec![TargetedEvent {
                    audience: Audience::Everyone,
                    event: SchnapsenViewEvent::PlayerToMove(self.players[*player]),
                }]
            }
            HandEvent::CardPlayed { player, card } => vec![TargetedEvent {
                audience: Audience::Everyone,
                event: SchnapsenViewEvent::CardPlayed {
                    player: self.players[*player],
                    card: *card,
                },
            }],
            HandEvent::TrickEnded { winner, points } => vec![TargetedEvent {
                audience: Audience::Everyone,
                event: SchnapsenViewEvent::TrickEnded {
                    winner: self.players[*winner],
                    points: *points,
                },
            }],
            HandEvent::MarriageDeclared { player, suit } => {
                vec![TargetedEvent {
                    audience: Audience::Everyone,
                    event: SchnapsenViewEvent::MarriageDeclared {
                        player: self.players[*player],
                        suit: *suit,
                    },
                }]
            }
            HandEvent::ResetActiveMarriage => {
                vec![]
            }
            HandEvent::MarriagePointsAwarded {
                player,
                suit,
                points,
            } => vec![TargetedEvent {
                audience: Audience::Everyone,
                event: SchnapsenViewEvent::MarriagePointsAwarded {
                    player: self.players[*player],
                    suit: *suit,
                    points: *points,
                },
            }],
            HandEvent::SwappedTrump {
                player,
                card: trump,
            } => vec![TargetedEvent {
                audience: Audience::Everyone,
                event: SchnapsenViewEvent::SwappedTrump {
                    player: self.players[*player],
                    trump: *trump,
                },
            }],
            HandEvent::ClosedStock(closed_stock) => vec![TargetedEvent {
                audience: Audience::Everyone,
                event: SchnapsenViewEvent::StockClosed {
                    player: self.players[closed_stock.player],
                },
            }],
            HandEvent::Ended { winner, points } => vec![TargetedEvent {
                audience: Audience::Everyone,
                event: SchnapsenViewEvent::HandEnded {
                    winner: self.players[*winner],
                    points: *points,
                },
            }],
        }
    }

    fn project_round_event(
        &self,
        event: &RoundEvent,
    ) -> TargetedEvent<SchnapsenViewEvent<SchnapsenCard>> {
        let event = match event {
            RoundEvent::Started { round } => SchnapsenViewEvent::RoundStarted { round: *round },
            RoundEvent::NextDealer(dealer) => SchnapsenViewEvent::NextDealer(self.players[*dealer]),
            RoundEvent::HandCreated => SchnapsenViewEvent::HandStarted,
            RoundEvent::HandPointsAwarded { player, points } => {
                SchnapsenViewEvent::HandPointsAwarded {
                    player: self.players[*player],
                    points: *points,
                }
            }
            RoundEvent::Ended { winner } => SchnapsenViewEvent::RoundEnded {
                winner: self.players[*winner],
            },
        };

        TargetedEvent {
            audience: Audience::Everyone,
            event,
        }
    }

    fn project_dealt_cards(
        &self,
        deals: &[(usize, Vec<SchnapsenCard>)],
    ) -> Vec<TargetedEvent<SchnapsenViewEvent<SchnapsenCard>>> {
        deals
            .iter()
            .map(|(player, cards)| {
                let cards = cards.iter().copied().collect();
                TargetedEvent {
                    audience: Audience::Only(self.players[*player]),
                    event: SchnapsenViewEvent::DrawCards(cards),
                }
            })
            .collect()
    }
}

impl EventProjector for SchnapsenViewProjector<'_> {
    type Event = GameEvent<SchnapsenCard>;
    type Output = TargetedEvent<SchnapsenViewEvent<SchnapsenCard>>;

    fn project(&self, events: &[Self::Event]) -> Vec<Self::Output> {
        events
            .iter()
            .flat_map(|event| self.project_event(event))
            .collect()
    }
}
