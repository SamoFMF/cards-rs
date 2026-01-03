use crate::schnapsen::event::SchnapsenViewEvent;
use crate::schnapsen::projector::SchnapsenViewProjector;
use cards_core::PlayerId;
use cards_core::audience::TargetedEvent;
use cards_core::game::{Game, GameMetadata};
use cards_game::engine::GameEngine;
use cards_game::projector::EventProjector;
use cards_game_schnapsen::common::card::SchnapsenCard;
use cards_game_schnapsen::common::event::GameEvent;
use cards_game_schnapsen::common::r#move::SchnapsenMove;
use cards_game_schnapsen::engine::SchnapsenEngine;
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
        events: &[GameEvent<SchnapsenCard>],
    ) -> Vec<TargetedEvent<SchnapsenViewEvent<SchnapsenCard>>> {
        let projector = SchnapsenViewProjector::new(&self.players);
        projector.project(events)
    }
}

impl Game for SchnapsenGame {
    type Move = SchnapsenMove<SchnapsenCard>;
    type Event = SchnapsenViewEvent<SchnapsenCard>;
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
    ) -> Result<Vec<TargetedEvent<Self::Event>>, Self::Error> {
        self.players = players.clone();
        self.is_active = true;

        let events = self.engine.start();
        Ok(self.map_events(&events))
    }

    fn apply_move(
        &mut self,
        player: PlayerId,
        mv: Self::Move,
    ) -> Result<Vec<TargetedEvent<Self::Event>>, Self::Error> {
        if !self.is_active {
            todo!()
        }

        match self.players.iter().position(|p| p == &player) {
            Some(player) => {
                let events = self.engine.apply_move(player, mv);
                debug!(?self.id, ?events, "Applied move");
                Ok(self.map_events(&events))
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
