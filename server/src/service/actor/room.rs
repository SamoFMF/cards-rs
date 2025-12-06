use crate::model::lobby::event::LobbyEvent;
use crate::model::room::event::RoomEvent;
use crate::state::AppState;
use cards_core::room::{Room, command::RoomCommand};
use std::sync::Arc;
use tokio::sync::mpsc;
use tracing::{debug, info};

pub struct RoomActor<R> {
    pub room: R,
    pub state: Arc<AppState>,
    pub command_rx: mpsc::Receiver<RoomCommand>,
    pub event_rx: mpsc::Receiver<RoomEvent>,
}

impl<R: Room> RoomActor<R> {
    pub fn new(
        room: R,
        state: Arc<AppState>,
        command_rx: mpsc::Receiver<RoomCommand>,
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

    async fn handle_command(&mut self, _command: RoomCommand) {
        todo!()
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
