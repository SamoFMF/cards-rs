use crate::model::player_registry::command::PlayerRegistryCommand;
use crate::model::player_registry::event::PlayerRegistryEvent;
use crate::state::AppState;
use cards_core::player::summary::PlayerSummary;
use cards_core::PlayerId;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::mpsc;
use tracing::info;
use cards_core::game::Game;

pub struct PlayerRegistryActor<G: Game> {
    pub players: HashMap<PlayerId, PlayerSummary>,
    pub state: Arc<AppState<G>>,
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
            state,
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
            PlayerRegistryEvent::Update(player) => {
                // todo: send to players (directly or indirectly)
                self.players.insert(player.id, player);
            }
        }
    }
}
