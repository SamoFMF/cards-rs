use crate::schnapsen::event::SchnapsenClientEvent;
use cards_core::PlayerId;
use cards_core::audience::Audience;
use cards_core::game::{Game, GameMetadata};
use cards_game::card::common::Suit;
use cards_game::engine::GameEngine;
use cards_game_schnapsen::common::card::{SchnapsenCard, SchnapsenValue};
use cards_game_schnapsen::common::event::GameEvent;
use cards_game_schnapsen::common::r#move::SchnapsenMove;
use cards_game_schnapsen::engine::SchnapsenEngine;
use cards_game_schnapsen::hand::event::HandEvent;
use cards_game_schnapsen::round::event::RoundEvent;
use std::convert::Infallible;
use tracing::debug;
use uuid::Uuid;

pub struct SchnapsenGame {
    id: Uuid,
    players: Vec<PlayerId>,
    engine: SchnapsenEngine,
    is_active: bool,
}

impl SchnapsenGame {
    fn map_events(
        &self,
        events: Vec<GameEvent<SchnapsenCard>>,
    ) -> Vec<(Audience, SchnapsenClientEvent<SchnapsenCard>)> {
        let mut client_events = Vec::with_capacity(events.len());
        for event in events {
            client_events.extend(self.map_event(event));
        }

        client_events
    }

    fn map_event(
        &self,
        event: GameEvent<SchnapsenCard>,
    ) -> Vec<(Audience, SchnapsenClientEvent<SchnapsenCard>)> {
        match event {
            GameEvent::Hand(event) => vec![self.map_hand_event(event)],
            GameEvent::Round(event) => vec![self.map_round_event(event)],
            GameEvent::PlayerToMove(player) => {
                vec![(
                    Audience::Everyone,
                    SchnapsenClientEvent::PlayerToMove(self.players[player]),
                )]
            }
            GameEvent::CardsDealt { deals } => self.map_dealt_cards(deals),
            GameEvent::DeckShuffled { .. } => vec![],
        }
    }

    fn map_hand_event(
        &self,
        event: HandEvent<SchnapsenCard>,
    ) -> (Audience, SchnapsenClientEvent<SchnapsenCard>) {
        let event = match event {
            HandEvent::Started { leader } => SchnapsenClientEvent::HandStarted {
                leader: self.players[leader],
                trump: SchnapsenCard::new(Suit::Clubs, SchnapsenValue::Queen), // todo: get trump - merge multiple events
            },
            HandEvent::TrumpCardSet(_) => todo!("This must be merged with `HandEvent::Started`"),
            HandEvent::CardPlayed { player, card } => SchnapsenClientEvent::CardPlayed {
                player: self.players[player],
                card,
            },
            HandEvent::TrickEnded { winner, points } => SchnapsenClientEvent::TrickEnded {
                winner: self.players[winner],
                points,
            },
            HandEvent::TrickPointsAwarded { player, points } => {
                SchnapsenClientEvent::TrickPointsAwarded {
                    player: self.players[player],
                    points,
                }
            }
            HandEvent::MarriageDeclared { player, suit } => {
                SchnapsenClientEvent::MarriageDeclared {
                    player: self.players[player],
                    suit,
                }
            }
            HandEvent::ResetActiveMarriage => {
                todo!("`HandEvent::ResetActiveMarriage` should be skipped")
            }
            HandEvent::MarriagePointsAwarded {
                player,
                suit,
                points,
            } => SchnapsenClientEvent::MarriagePointsAwarded {
                player: self.players[player],
                suit,
                points,
            },
            HandEvent::SwappedTrump { player, trump } => SchnapsenClientEvent::SwappedTrump {
                player: self.players[player],
                trump,
            },
            HandEvent::ClosedStock { player, .. } => SchnapsenClientEvent::StockClosed {
                player: self.players[player],
            },
            HandEvent::Ended { winner, points } => SchnapsenClientEvent::HandEnded {
                winner: self.players[winner],
                points,
            },
        };

        (Audience::Everyone, event)
    }

    fn map_round_event(
        &self,
        event: RoundEvent,
    ) -> (Audience, SchnapsenClientEvent<SchnapsenCard>) {
        let event = match event {
            RoundEvent::Started { round } => SchnapsenClientEvent::RoundStarted { round },
            RoundEvent::HandCreated => todo!("`RoundEvent::HandCreated` should be skipped"),
            RoundEvent::HandPointsAwarded { player, points } => {
                SchnapsenClientEvent::HandPointsAwarded {
                    player: self.players[player],
                    points,
                }
            }
            RoundEvent::Ended { winner } => SchnapsenClientEvent::RoundEnded {
                winner: self.players[winner],
            },
        };

        (Audience::Everyone, event)
    }

    fn map_dealt_cards(
        &self,
        deals: Vec<(usize, Vec<SchnapsenCard>)>,
    ) -> Vec<(Audience, SchnapsenClientEvent<SchnapsenCard>)> {
        deals
            .into_iter()
            .map(|(player, cards)| {
                (
                    Audience::Player(self.players[player]),
                    SchnapsenClientEvent::DrawCards(cards),
                )
            })
            .collect()
    }
}

impl Game for SchnapsenGame {
    type Move = SchnapsenMove<SchnapsenCard>;
    type Event = SchnapsenClientEvent<SchnapsenCard>;
    type State = ();
    type Error = Infallible;

    fn metadata(&self) -> GameMetadata {
        GameMetadata {
            name: "Schnapsen",
            capacity: 2,
        }
    }

    fn new() -> Self {
        Self {
            id: Uuid::new_v4(),
            players: Vec::new(),
            engine: SchnapsenEngine::create(),
            is_active: false,
        }
    }

    fn start(
        &mut self,
        players: Vec<PlayerId>,
    ) -> Result<Vec<(Audience, Self::Event)>, Self::Error> {
        self.players = players.clone();
        self.is_active = true;

        let events = self.engine.start();
        Ok(self.map_events(events))
    }

    fn apply_move(
        &mut self,
        player: PlayerId,
        mv: Self::Move,
    ) -> Result<Vec<(Audience, Self::Event)>, Self::Error> {
        if !self.is_active {
            todo!()
        }

        match self.players.iter().position(|p| p == &player) {
            Some(player) => {
                let events = self.engine.apply_move(player, mv);
                debug!(?self.id, ?events, "Applied move");
                Ok(self.map_events(events))
            }
            None => todo!(),
        }
    }

    fn get_state(&self) -> Self::State {
        todo!()
    }

    fn is_over(&self) -> bool {
        todo!()
    }
}
