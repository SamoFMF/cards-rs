use crate::game::model::command::GameCommand;
use crate::room::event_broadcaster::EventBroadcaster;
use crate::server::state::AppState;
use cards_core::PlayerId;
use cards_core::audience::TargetedEvent;
use cards_core::game::{Game, GameId};
use std::ops::ControlFlow;
use std::sync::Arc;
use tokio::sync::mpsc;
use tracing::{debug, info};

const GAME_TOPIC: &str = "game";

pub struct GameActor<G: Game> {
    pub id: GameId,
    pub players: Vec<PlayerId>,
    pub game: G,
    pub state: Arc<AppState<G>>,
    pub command_rx: mpsc::Receiver<GameCommand<G::State, G::Move>>,
    pub topic: String,
}

impl<G: Game> GameActor<G> {
    pub fn new(
        id: GameId,
        players: Vec<PlayerId>,
        game: G,
        state: Arc<AppState<G>>,
        command_rx: mpsc::Receiver<GameCommand<G::State, G::Move>>,
    ) -> Self {
        let topic = format!("{GAME_TOPIC}:{}", id.0);
        Self {
            id,
            players,
            game,
            state,
            command_rx,
            topic,
        }
    }

    pub async fn run(mut self) {
        let game_id = self.id;
        info!(?game_id, "Game actor started");

        self.state.connection_manager.add_topic(self.topic.clone());

        let events = self.game.start(self.players.clone()).unwrap();
        self.broadcast_events(events);

        while let Some(command) = self.command_rx.recv().await {
            if self.handle_command(command).await.is_break() {
                break;
            }
        }

        self.state.connection_manager.remove_topic(&self.topic);

        info!(?game_id, "Game actor stopped");
    }

    async fn handle_command(&mut self, command: GameCommand<G::State, G::Move>) -> ControlFlow<()> {
        let game_id = self.id;
        match command {
            GameCommand::Connect(connection_id) => {
                self.state
                    .connection_manager
                    .subscribe(&self.topic, connection_id);
            }
            GameCommand::Metadata(tx) => {
                let metadata = self.game.metadata();
                debug!(?game_id, ?metadata, "Received request for metadata");
                tx.send(metadata).unwrap();
            }
            GameCommand::Snapshot(tx) => {
                debug!(?game_id, "Received request for snapshot");
                tx.send(self.game.get_state()).unwrap();
            }
            GameCommand::Play(player_id, mv) => {
                debug!(?player_id, ?game_id, ?mv, "Played move");
                if let Ok(events) = self.game.apply_move(player_id, mv) {
                    self.broadcast_events(events);

                    if self.game.is_over() {
                        return ControlFlow::Break(());
                    }
                }
            }
        };

        ControlFlow::Continue(())
    }

    fn broadcast_events(&self, events: Vec<TargetedEvent<G::Event>>) {
        let broadcaster = EventBroadcaster::new(&self.topic, Arc::clone(&self.state));
        broadcaster.broadcast(events);
    }
}
