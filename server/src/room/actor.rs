use crate::lobby::model::event::LobbyEvent;
use crate::room::model::command::{GameCommand, RoomCommand};
use crate::room::model::event::RoomEvent;
use crate::server::state::AppState;
use cards_core::game::Game;
use cards_core::room::Room;
use std::sync::Arc;
use tokio::sync::mpsc;
use tracing::{debug, info};

pub struct RoomActor<R, G: Game> {
    pub room: R,
    pub state: Arc<AppState<G>>,
    pub command_rx: mpsc::Receiver<RoomCommand<G::State, G::Move>>,
    pub event_rx: mpsc::Receiver<RoomEvent>,
}

impl<R: Room> RoomActor<R, R::Game> {
    pub fn new(
        room: R,
        state: Arc<AppState<R::Game>>,
        command_rx: mpsc::Receiver<RoomCommand<<R::Game as Game>::State, <R::Game as Game>::Move>>,
        event_rx: mpsc::Receiver<RoomEvent>,
    ) -> Self {
        Self {
            room,
            state,
            command_rx,
            event_rx,
        }
    }

    pub async fn run(mut self) {
        let room_id = self.room.id();
        info!(?room_id, "Room actor started");

        loop {
            tokio::select! {
                Some(command) = self.command_rx.recv() => self.handle_command(command).await,
                Some(event) = self.event_rx.recv() => self.handle_event(event).await,
                else => break,
            }
        }

        info!(?room_id, "Room actor stopped");
    }

    async fn handle_command(
        &mut self,
        command: RoomCommand<<R::Game as Game>::State, <R::Game as Game>::Move>,
    ) {
        let room_id = self.room.id();
        match command {
            RoomCommand::Game(command) => match command {
                GameCommand::Metadata(tx) => {
                    debug!(
                        ?room_id,
                        metadata = ?self.room.game().metadata(),
                        "Received request for metadata"
                    );
                    tx.send(self.room.game().metadata().clone()).unwrap();
                }
                GameCommand::Snapshot(tx) => {
                    debug!(?room_id, "Received request for snapshot");
                    tx.send(self.room.game().get_state().clone()).unwrap();
                }
                GameCommand::Play(player_id, mv) => {
                    debug!(?player_id, ?room_id, ?mv, "Played move");
                    self.room.game_mut().apply_move(player_id, mv).unwrap();
                }
            },
        }
    }

    async fn handle_event(&mut self, event: RoomEvent) {
        let room_id = self.room.id();
        match event {
            RoomEvent::Close(player_id) => {
                if self.room.close(Some(player_id)) {
                    debug!(?player_id, ?room_id, "Room closed");
                    self.send_lobby_event(LobbyEvent::CloseRoom(room_id)).await;
                }
            }
            RoomEvent::Join(player_id) => {
                debug!(?player_id, ?room_id, "Trying to join room");
                if self.room.join(player_id) {
                    debug!(?player_id, ?room_id, "Player joined the room");
                    self.send_lobby_event(LobbyEvent::UpdateRoom((&self.room).into()))
                        .await;
                }
            }
            RoomEvent::Leave(player_id) => {
                debug!(?player_id, ?room_id, "Trying to leave room");
                if self.room.leave(player_id) {
                    debug!(?player_id, ?room_id, "Player left the room");
                    self.send_lobby_event(LobbyEvent::UpdateRoom((&self.room).into()))
                        .await;
                    if self.room.close(None) {
                        debug!(?player_id, ?room_id, "Closing the room");
                        self.send_lobby_event(LobbyEvent::CloseRoom(room_id)).await;
                    }
                }
            }
            RoomEvent::StartGame(player_id) => {
                if self.room.start_game(player_id) {
                    debug!(?player_id, ?room_id, "Game started");
                    self.send_lobby_event(LobbyEvent::UpdateRoom((&self.room).into()))
                        .await;
                }
            }
        };
    }

    async fn send_lobby_event(&self, event: LobbyEvent) {
        self.state.lobby.event_tx.send(event).await.unwrap();
    }
}
