use crate::player_registry::model::command::PlayerRegistryCommand;
use crate::player_registry::model::event::PlayerRegistryEvent;
use crate::server::state::AppState;
use cards_core::PlayerId;
use cards_core::game::Game;
use cards_core::player::summary::PlayerSummary;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::mpsc;
use tracing::info;

pub struct PlayerRegistryActor<G: Game> {
    pub players: HashMap<PlayerId, PlayerSummary>,
    pub _state: Arc<AppState<G>>,
    pub command_rx: mpsc::Receiver<PlayerRegistryCommand>,
    pub event_rx: mpsc::Receiver<PlayerRegistryEvent>,
}

impl<G: Game> PlayerRegistryActor<G> {
    pub fn new(
        state: Arc<AppState<G>>,
        command_rx: mpsc::Receiver<PlayerRegistryCommand>,
        event_rx: mpsc::Receiver<PlayerRegistryEvent>,
    ) -> Self {
        Self {
            players: HashMap::new(),
            _state: state,
            command_rx,
            event_rx,
        }
    }

    pub async fn run(mut self) {
        info!("Player registry started");

        loop {
            tokio::select! {
                Some(command) = self.command_rx.recv() => self.handle_command(command).await,
                Some(event) = self.event_rx.recv() => self.handle_event(event).await,
                else => break,
            }
        }

        info!("Player registry stopped");
    }

    async fn handle_command(&mut self, command: PlayerRegistryCommand) {
        match command {
            PlayerRegistryCommand::Get(player_id, tx) => {
                let player = self.players.get(&player_id).cloned();
                tx.send(player).unwrap();
            }
            PlayerRegistryCommand::GetAll(tx) => {
                let players = self.players.values().cloned().collect();
                tx.send(players).unwrap();
            }
        }
    }

    async fn handle_event(&mut self, event: PlayerRegistryEvent) {
        match event {
            PlayerRegistryEvent::Register(player) => {
                // todo: send to players (directly or indirectly)
                self.players.insert(player.id, player);
            }
        }
    }
}
