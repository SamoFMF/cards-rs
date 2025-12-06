use crate::model::lobby::command::{LobbyAction, LobbyCommand};
use crate::state::AppState;
use axum::body::Bytes;
use axum::extract::ws::{Message, WebSocket};
use cards_core::PlayerId;
use futures_util::stream::{SplitSink, SplitStream, StreamExt};
use futures_util::SinkExt;
use protocol::message::ClientMessage;
use protocol::request::lobby::LobbyRequest;
use protocol::utils::{deserialize, serialize};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::mpsc;
use tracing::{error, info};
use uuid::Uuid;

pub struct PlayerActor {
    socket: Socket,
    who: SocketAddr,
    state: Arc<AppState>,
}

struct Socket {
    sender: SplitSink<WebSocket, Message>,
    receiver: SplitStream<WebSocket>,
}

impl PlayerActor {
    pub fn new(socket: WebSocket, who: SocketAddr, state: Arc<AppState>) -> Self {
        let (sender, receiver) = socket.split();
        let socket = Socket { sender, receiver };

        Self { socket, who, state }
    }

    pub async fn run(mut self) {
        let player_id = PlayerId(Uuid::new_v4());
        info!(?player_id, ?self.who, "Player actor started");

        // todo: move both channel/ws-related lines out of `run`
        let (tx, mut rx) = mpsc::unbounded_channel();
        self.state.connections.insert(player_id, tx);

        loop {
            tokio::select! {
                Some(Ok(msg)) = self.socket.receiver.next() => if let Err(err) = self.handle_client_message(msg, player_id).await {
                    error!(?err, "Error handling client message");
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

        self.state.connections.remove(&player_id);

        info!(?player_id, ?self.who, "Player actor stopped");
    }

    // todo: result, generic type for ClientMessage
    async fn handle_client_message(&self, msg: Message, player_id: PlayerId) -> Result<(), ()> {
        info!(?msg, "Received msg");

        let msg = match msg {
            Message::Binary(bytes) => deserialize::<ClientMessage<()>>(&bytes).unwrap(), // todo: unwrap
            Message::Text(text) => deserialize::<ClientMessage<()>>(text.as_bytes()).unwrap(), // todo: unwrap
            Message::Close(_) => {
                info!(?player_id, "Received close message");
                return Ok(());
            }
            _ => {
                info!(?player_id, "Received unknown message");
                return Ok(());
            }
        };

        match msg {
            ClientMessage::Lobby(request) => {
                let action = match request {
                    LobbyRequest::CreateRoom => LobbyAction::CreateRoom,
                    LobbyRequest::JoinRoom(room_id) => LobbyAction::JoinRoom(room_id),
                    LobbyRequest::LeaveRoom(room_id) => LobbyAction::LeaveRoom(room_id),
                    LobbyRequest::CloseRoom(room_id) => LobbyAction::CloseRoom(room_id),
                };

                let command = LobbyCommand { player_id, action };
                self.state.lobby.command_tx.send(command).await.unwrap(); // todo
            }
            ClientMessage::Game(_) => todo!(),
        }

        Ok(())
    }
}
