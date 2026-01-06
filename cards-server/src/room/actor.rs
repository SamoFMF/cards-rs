use crate::game::actor::GameActor;
use crate::game::model::command::GameCommand;
use crate::game::state::GameSenders;
use crate::lobby::model::event::LobbyEvent;
use crate::room::model::command::RoomCommand;
use crate::room::model::event::RoomEvent;
use crate::server::state::AppState;
use cards_core::game::{Game, GameId};
use cards_core::room::Room;
use std::ops::ControlFlow;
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

        let mut start_game = false;
        loop {
            tokio::select! {
                Some(command) = self.command_rx.recv() => self.handle_command(command).await,
                Some(event) = self.event_rx.recv() => if let ControlFlow::Break(start) = self.handle_event(event).await {
                    start_game = start;
                    break;
                },
                else => break,
            }
        }

        self.state.rooms.remove(&room_id);

        info!(?room_id, "Room actor stopped");

        if start_game {
            self.create_game();
        }
    }

    fn create_game(self) {
        let game_id = GameId(self.room.id().0);
        let (command_tx, command_rx) = mpsc::channel(32);
        let game_senders = GameSenders { command_tx };

        self.state.games.insert(game_id, game_senders);

        let game = R::Game::new();
        let actor = GameActor::new(
            game_id,
            self.room.players().to_vec(),
            game,
            self.state,
            command_rx,
        );
        tokio::spawn(actor.run());
    }

    async fn handle_command(
        &mut self,
        command: RoomCommand<<R::Game as Game>::State, <R::Game as Game>::Move>,
    ) {
        let room_id = self.room.id();
        match command {
            RoomCommand::Game(command) => match command {
                GameCommand::Connect(_connection_id) => {
                    // todo(1): this shouldn't be here anymore
                    unimplemented!("`GameCommand::Connect` not supported in room)");
                }
                GameCommand::Metadata(tx) => {
                    // todo(1): this should likely be something static?
                    //  maybe a combination of static game metadata & room-specific game settings?
                    debug!(
                        ?room_id,
                        metadata = ?self.room.game().metadata(),
                        "Received request for metadata"
                    );
                    tx.send(self.room.game().metadata().clone()).unwrap();
                }
                GameCommand::Snapshot(_tx) => {
                    // todo(1): this shouldn't be here anymore
                    unimplemented!("`GameCommand::Snapshot` not supported in room)");
                    // debug!(?room_id, "Received request for snapshot");
                    // tx.send(self.room.game().get_state().clone()).unwrap();
                }
                GameCommand::Play(_player_id, _mv) => {
                    // todo(1): this shouldn't be here anymore
                    unimplemented!("`GameCommand::Play` not supported in room)");
                    // debug!(?player_id, ?room_id, ?mv, "Played move");
                    // if let Ok(events) = self.room.game_mut().apply_move(player_id, mv) {
                    //     self.broadcast_events(events);
                    // }
                }
            },
        }
    }

    async fn handle_event(&mut self, event: RoomEvent) -> ControlFlow<bool> {
        let room_id = self.room.id();
        match event {
            RoomEvent::Close(player_id) => {
                if self.room.close(Some(player_id)) {
                    debug!(?player_id, ?room_id, "Room closed");
                    self.send_lobby_event(LobbyEvent::CloseRoom(room_id)).await;

                    return ControlFlow::Break(false);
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

                        return ControlFlow::Break(false);
                    }
                }
            }
            RoomEvent::StartGame(player_id) => {
                if self.room.start_game(player_id) {
                    debug!(?player_id, ?room_id, "Game started");
                    self.send_lobby_event(LobbyEvent::UpdateRoom((&self.room).into()))
                        .await;

                    return ControlFlow::Break(true);
                }
            }
        };

        ControlFlow::Continue(())
    }

    async fn send_lobby_event(&self, event: LobbyEvent) {
        self.state.lobby.event_tx.send(event).await.unwrap();
    }
}
