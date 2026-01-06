use crate::lobby::model::command::{LobbyAction, LobbyCommand};
use crate::lobby::model::event::LobbyEvent;
use crate::room::actor::RoomActor;
use crate::room::model::event::RoomEvent;
use crate::room::state::RoomSenders;
use crate::server::state::AppState;
use cards_core::game::Game;
use cards_core::room::RoomSummary;
use cards_core::{
    PlayerId,
    lobby::Lobby,
    room::{Room, RoomId},
};
use cards_protocol::message::ServerMessage;
use cards_protocol::response::lobby::LobbyResponse;
use std::sync::Arc;
use tokio::sync::mpsc;
use tracing::info;

const LOBBY_TOPIC: &str = "lobby";

pub struct LobbyActor<L, G: Game> {
    pub lobby: L,
    pub state: Arc<AppState<G>>,
    pub command_rx: mpsc::Receiver<LobbyCommand>,
    pub event_rx: mpsc::Receiver<LobbyEvent>,
}

impl<L: Lobby, G: Game> LobbyActor<L, G> {
    pub fn new(
        lobby: L,
        state: Arc<AppState<G>>,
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

    pub async fn run<R>(mut self)
    where
        R: Room<Game = G>,
    {
        info!("Lobby actor started");

        self.state
            .connection_manager
            .add_topic(LOBBY_TOPIC.to_string());

        loop {
            tokio::select! {
                Some(command) = self.command_rx.recv() => self.handle_command::<R>(command).await,
                Some(event) = self.event_rx.recv() => self.handle_event(event).await,
                else => break,
            }
        }

        self.state.connection_manager.remove_topic(LOBBY_TOPIC);

        info!("Lobby actor stopped");
    }

    async fn handle_command<R>(&mut self, command: LobbyCommand)
    where
        R: Room<Game = G>,
    {
        let player_id = command.player_id;
        match command.action {
            LobbyAction::Join(connection_id) => {
                self.lobby.insert_player(player_id);
                self.state
                    .connection_manager
                    .subscribe(LOBBY_TOPIC, connection_id);
            }
            LobbyAction::Leave(connection_id) => {
                self.lobby.remove_player(&player_id);
                self.state
                    .connection_manager
                    .unsubscribe(LOBBY_TOPIC, &connection_id);
                for room in self.lobby.list_rooms() {
                    self.send_room_event(room.id, RoomEvent::Leave(player_id))
                        .await;
                }
            }
            LobbyAction::CreateRoom => self.create_room::<R>(player_id),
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
            LobbyAction::StartRoom(room_id) => {
                self.send_room_event(room_id, RoomEvent::StartGame(player_id))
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
            LobbyEvent::UpdateRoom(room_summary) => {
                if let Some(room) = self.lobby.get_room_mut(&room_summary.id) {
                    *room = room_summary;
                    let msg = LobbyResponse::UpdateRoom(room.clone());
                    self.send_to_players(msg);
                }
            }
            LobbyEvent::CloseRoom(room_id) => {
                if let Some(room) = self.lobby.remove_room(&room_id) {
                    self.state.rooms.remove(&room_id);

                    let msg = LobbyResponse::RemoveRoom(room.id);
                    self.send_to_players(msg);
                }
            }
        }
    }

    fn create_room<R>(&mut self, owner_id: PlayerId)
    where
        R: Room<Game = G>,
    {
        let room = R::open(owner_id);
        let room_id = room.id();
        let room_summary: RoomSummary = (&room).into();

        let (command_tx, command_rx) = mpsc::channel(32);
        let (event_tx, event_rx) = mpsc::channel(32);
        let room_senders = RoomSenders {
            command_tx,
            event_tx,
        };

        self.state.rooms.insert(room_id, room_senders);
        self.lobby.add_room(room_id, room_summary.clone());

        let actor = RoomActor::new(room, Arc::clone(&self.state), command_rx, event_rx);
        tokio::spawn(actor.run());

        let msg = LobbyResponse::AddRoom(room_summary);
        self.send_to_players(msg);
    }

    async fn send_room_event(&self, room_id: RoomId, event: RoomEvent) {
        if let Some(room) = self.state.rooms.get(&room_id) {
            room.event_tx.send(event).await.unwrap();
        }
    }

    fn send_to_players(&self, msg: LobbyResponse) {
        let msg = ServerMessage::Lobby(msg);
        self.state
            .connection_manager
            .send_to_topic(LOBBY_TOPIC, msg);
    }
}
