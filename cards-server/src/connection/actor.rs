use crate::connection::ConnectionId;
use crate::game::model::command::GameCommand;
use crate::lobby::model::command::{LobbyAction, LobbyCommand};
use crate::player_registry::model::event::PlayerRegistryEvent;
use crate::server::state::AppState;
use axum::body::Bytes;
use axum::extract::ws::{Message, WebSocket};
use cards_core::PlayerId;
use cards_core::game::Game;
use cards_core::player::summary::PlayerSummary;
use cards_protocol::message::ClientMessage;
use cards_protocol::request::game::{GameRequest, GameRoomRequest};
use cards_protocol::request::lobby::LobbyRequest;
use cards_protocol::request::room::RoomRequest;
use cards_protocol::utils::{deserialize, serialize};
use futures_util::SinkExt;
use futures_util::stream::{SplitSink, SplitStream, StreamExt};
use std::net::SocketAddr;
use std::ops::ControlFlow;
use std::sync::Arc;
use tokio::sync::mpsc;
use tracing::{error, info};
use uuid::Uuid;

pub struct ConnectionActor<G: Game> {
    player_id: PlayerId,
    socket: Socket,
    who: SocketAddr,
    state: Arc<AppState<G>>,
}

struct Socket {
    sender: SplitSink<WebSocket, Message>,
    receiver: SplitStream<WebSocket>,
}

impl<G: Game> ConnectionActor<G> {
    pub fn new(
        player_id: PlayerId,
        socket: WebSocket,
        who: SocketAddr,
        state: Arc<AppState<G>>,
    ) -> Self {
        let (sender, receiver) = socket.split();
        let socket = Socket { sender, receiver };

        Self {
            player_id,
            socket,
            who,
            state,
        }
    }

    pub async fn run(mut self) {
        let player_id = self.player_id;
        let connection_id = ConnectionId(Uuid::new_v4());
        info!(?player_id, ?connection_id, ?self.who, "Player actor started");

        // todo: move both channel/ws-related lines out of `run`
        let (tx, mut rx) = mpsc::unbounded_channel();

        self.state
            .connection_manager
            .connect(player_id, connection_id, tx);

        self.state
            .player_registry
            .event_tx
            .send(PlayerRegistryEvent::Register(PlayerSummary {
                id: player_id,
            }))
            .await
            .unwrap();

        loop {
            tokio::select! {
                Some(Ok(msg)) = self.socket.receiver.next() => match self.handle_client_message(msg, player_id, connection_id).await {
                    Ok(ControlFlow::Break(_)) => {
                        break;
                    }
                    Err(err) => {error!(?err, "Error handling client message");}
                    _ => {}
                },
                Some(msg) = rx.recv() => {
                    let msg = serialize(&msg).unwrap(); // todo: unwrap
                    if let Err(_err) = self.socket.sender.send(Message::Binary(Bytes::from(msg))).await {
                        break;
                    }
                },
                else => break,
            }
        }

        self.state
            .lobby
            .command_tx
            .send(LobbyCommand {
                player_id,
                action: LobbyAction::Leave(connection_id),
            })
            .await
            .unwrap();

        self.state.connection_manager.disconnect(&connection_id);

        info!(?player_id, ?connection_id, ?self.who, "Player actor stopped");
    }

    // todo: result, generic type for ClientMessage
    async fn handle_client_message(
        &self,
        msg: Message,
        player_id: PlayerId,
        connection_id: ConnectionId,
    ) -> Result<ControlFlow<()>, ()> {
        info!(?msg, "Received msg");

        let msg = match msg {
            Message::Binary(bytes) => deserialize::<ClientMessage<G::Move>>(&bytes).unwrap(), // todo: unwrap
            Message::Text(text) => deserialize::<ClientMessage<G::Move>>(text.as_bytes()).unwrap(), // todo: unwrap
            Message::Close(_) => {
                info!(?player_id, "Received close message");
                return Ok(ControlFlow::Break(()));
            }
            _ => {
                info!(?player_id, "Received unknown message");
                return Ok(ControlFlow::Continue(()));
            }
        };

        match msg {
            ClientMessage::Lobby(request) => {
                let action = match request {
                    LobbyRequest::Join => LobbyAction::Join(connection_id),
                    LobbyRequest::Leave => LobbyAction::Leave(connection_id),
                };

                let command = LobbyCommand { player_id, action };
                self.state.lobby.command_tx.send(command).await.unwrap(); // todo
            }
            ClientMessage::Room(request) => {
                let action = match request {
                    RoomRequest::Create => LobbyAction::CreateRoom,
                    RoomRequest::Join(room_id) => LobbyAction::JoinRoom(room_id),
                    RoomRequest::Leave(room_id) => LobbyAction::LeaveRoom(room_id),
                    RoomRequest::Close(room_id) => LobbyAction::CloseRoom(room_id),
                    RoomRequest::Start(room_id) => LobbyAction::StartRoom(room_id),
                };

                let command = LobbyCommand { player_id, action };
                self.state.lobby.command_tx.send(command).await.unwrap(); // todo
            }
            ClientMessage::Game(request) => {
                // todo(3): remove game_id from GameRequest & get it from handler
                let GameRequest { game_id, request } = request;
                if let Some(game) = self.state.games.get(&game_id) {
                    match request {
                        GameRoomRequest::Connect => {
                            game.command_tx
                                .send(GameCommand::Connect(connection_id))
                                .await
                                .unwrap();
                        }
                        GameRoomRequest::Play(mv) => {
                            game.command_tx
                                .send(GameCommand::Play(player_id, mv))
                                .await
                                .unwrap();
                        }
                    }
                }
            }
        }

        Ok(ControlFlow::Continue(()))
    }
}
