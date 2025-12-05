use crate::model::lobby::command::{LobbyAction, LobbyCommand};
use crate::model::lobby::event::LobbyEvent;
use crate::model::room::event::RoomEvent;
use crate::service::actor::room::RoomActor;
use crate::state::AppState;
use crate::state::room::RoomSenders;
use cards_core::{
    PlayerId,
    lobby::Lobby,
    room::{Room, RoomId},
};
use std::sync::Arc;
use tokio::sync::mpsc;
use tracing::info;

pub struct LobbyActor<L: Lobby> {
    pub lobby: L,
    pub state: Arc<AppState>,
    pub command_rx: mpsc::Receiver<LobbyCommand>,
    pub event_rx: mpsc::Receiver<LobbyEvent>,
}

impl<L: Lobby> LobbyActor<L> {
    pub fn new(
        lobby: L,
        state: Arc<AppState>,
        command_rx: mpsc::Receiver<LobbyCommand>,
        event_rx: mpsc::Receiver<LobbyEvent>,
    ) -> Self {
        Self {
            lobby,
            state,
            command_rx,
            event_rx,
        }
    }

    pub async fn run<R: Room>(mut self) {
        info!("Lobby actor started");

        loop {
            tokio::select! {
                Some(command) = self.command_rx.recv() => self.handle_command::<R>(command).await,
                Some(event) = self.event_rx.recv() => self.handle_event(event).await,
                else => break,
            }
        }

        info!("Lobby actor stopped");
    }

    async fn handle_command<R: Room>(&mut self, command: LobbyCommand) {
        let player_id = command.player_id;
        match command.action {
            LobbyAction::CreateRoom => self.create_room::<R>(player_id).await,
            LobbyAction::JoinRoom(room_id) => {
                self.send_room_event(room_id, RoomEvent::Join(player_id))
                    .await
            }
            LobbyAction::LeaveRoom(room_id) => {
                self.send_room_event(room_id, RoomEvent::Leave(player_id))
                    .await
            }
            LobbyAction::CloseRoom(room_id) => {
                self.send_room_event(room_id, RoomEvent::Close(player_id))
                    .await
            }
            LobbyAction::ListRooms(sender) => {
                let rooms = self.lobby.list_rooms().into_iter().cloned().collect();
                sender.send(rooms).unwrap();
            }
        }
    }

    async fn handle_event(&mut self, event: LobbyEvent) {
        match event {
            LobbyEvent::JoinRoom(_, room_id) => {
                if let Some(room) = self.lobby.get_room_mut(&room_id) {
                    room.num_players += 1;
                }
            }
            LobbyEvent::LeaveRoom(_, room_id) => {
                if let Some(room) = self.lobby.get_room_mut(&room_id) {
                    room.num_players -= 1;
                }
            }
            LobbyEvent::CloseRoom(room_id) => {
                self.lobby.remove_room(&room_id);
                self.state.rooms.remove(&room_id);
            }
        }
    }

    async fn create_room<R: Room>(&mut self, owner_id: PlayerId) {
        let room = R::open(owner_id);
        let room_id = room.id();

        let (command_tx, command_rx) = mpsc::channel(32);
        let (event_tx, event_rx) = mpsc::channel(32);
        let room_senders = RoomSenders {
            command_tx,
            event_tx,
        };

        self.state.rooms.insert(room_id, room_senders);
        self.lobby.add_room(room_id, (&room).into());

        let actor = RoomActor::new(room, Arc::clone(&self.state), command_rx, event_rx);
        tokio::spawn(actor.run());
    }

    async fn send_room_event(&self, room_id: RoomId, event: RoomEvent) {
        if let Some(room) = self.state.rooms.get(&room_id) {
            room.event_tx.send(event).await.unwrap();
        }
    }
}
