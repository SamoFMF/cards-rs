use crate::server::state::AppState;
use cards_core::audience::Audience;
use cards_core::game::Game;
use cards_protocol::message::ServerMessage;
use cards_protocol::response::game::GameResponse;
use std::sync::Arc;

pub struct EventBroadcaster<'a, G: Game> {
    topic: &'a str,
    state: Arc<AppState<G>>,
}

impl<'a, G: Game> EventBroadcaster<'a, G> {
    pub fn new(topic: &'a str, state: Arc<AppState<G>>) -> Self {
        Self { topic, state }
    }

    pub fn broadcast(&self, events: Vec<(Audience, G::Event)>) {
        for (audience, event) in events {
            match audience {
                Audience::Everyone => self
                    .state
                    .connection_manager
                    .send_to_topic(self.topic, ServerMessage::Game(GameResponse::Event(event))),
                Audience::Player(player) => self.state.connection_manager.send_to_topic_player(
                    self.topic,
                    &player,
                    ServerMessage::Game(GameResponse::Event(event)),
                ),
                Audience::Server => {}
            }
        }
    }
}
