use crate::lobby::model::event::LobbyEvent;
use crate::room::event_broadcaster::EventBroadcaster;
use crate::room::model::command::{GameCommand, RoomCommand};
use crate::room::model::event::RoomEvent;
use crate::server::state::AppState;
use cards_core::audience::TargetedEvent;
use cards_core::game::Game;
use cards_core::room::Room;
use cards_protocol::message::ServerMessage;
use cards_protocol::response::game::GameResponse;
use std::sync::Arc;
use tokio::sync::mpsc;
use tracing::{debug, info};

const ROOM_TOPIC: &str = "room";

pub struct RoomActor<R, G: Game> {
    pub room: R,
    pub state: Arc<AppState<G>>,
    pub command_rx: mpsc::Receiver<RoomCommand<G::State, G::Move>>,
    pub event_rx: mpsc::Receiver<RoomEvent>,
    pub topic: String,
}

impl<R: Room> RoomActor<R, R::Game> {
    pub fn new(
        room: R,
        state: Arc<AppState<R::Game>>,
        command_rx: mpsc::Receiver<RoomCommand<<R::Game as Game>::State, <R::Game as Game>::Move>>,
        event_rx: mpsc::Receiver<RoomEvent>,
    ) -> Self {
        let topic = format!("{ROOM_TOPIC}:{}", room.id().0);
        Self {
            room,
            state,
            command_rx,
            event_rx,
            topic,
        }
    }

    pub async fn run(mut self) {
        let room_id = self.room.id();
        info!(?room_id, "Room actor started");

        self.state.connection_manager.add_topic(self.topic.clone());

        self.state
            .connection_manager
            .subscribe(&self.topic, self.room.owner());

        loop {
            tokio::select! {
                Some(command) = self.command_rx.recv() => self.handle_command(command).await,
                Some(event) = self.event_rx.recv() => self.handle_event(event).await,
                else => break,
            }
        }

        self.state.connection_manager.remove_topic(&self.topic);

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
                    if let Ok(events) = self.room.game_mut().apply_move(player_id, mv) {
                        self.broadcast_events(events);
                    }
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
                    self.state
                        .connection_manager
                        .subscribe(&self.topic, player_id);
                    self.send_lobby_event(LobbyEvent::UpdateRoom((&self.room).into()))
                        .await;
                }
            }
            RoomEvent::Leave(player_id) => {
                debug!(?player_id, ?room_id, "Trying to leave room");
                if self.room.leave(player_id) {
                    debug!(?player_id, ?room_id, "Player left the room");
                    self.state
                        .connection_manager
                        .unsubscribe(&self.topic, &player_id);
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

                    // Start game
                    // todo: consider moving into Room::start_game
                    let players = self.room.players().to_vec();
                    if let Ok(events) = self.room.game_mut().start(players.clone()) {
                        self.state.connection_manager.send_to_topic(
                            &self.topic,
                            ServerMessage::Game(GameResponse::Started { room_id, players }),
                        );

                        self.broadcast_events(events);
                    }
                }
            }
        };
    }

    async fn send_lobby_event(&self, event: LobbyEvent) {
        self.state.lobby.event_tx.send(event).await.unwrap();
    }

    fn broadcast_events(&self, events: Vec<TargetedEvent<<R::Game as Game>::Event>>) {
        let broadcaster = EventBroadcaster::new(&self.topic, Arc::clone(&self.state));
        broadcaster.broadcast(events);
    }
}
