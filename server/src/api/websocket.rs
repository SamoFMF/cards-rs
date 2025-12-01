use crate::state::AppState;
use axum::body::Bytes;
use axum::extract::ws::{CloseFrame, Message, Utf8Bytes, WebSocket};
use axum::extract::{ws, ConnectInfo, State, WebSocketUpgrade};
use axum::response::IntoResponse;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::mpsc;
use tracing::{error, info};
use uuid::Uuid;

#[tracing::instrument(skip(state))]
pub async fn handler(
    ws: WebSocketUpgrade,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    info!("{addr} connected");
    ws.on_upgrade(move |socket| handle_socket(socket, addr, state))
}

async fn handle_socket(mut socket: WebSocket, who: SocketAddr, state: Arc<AppState>) {
    let (tx, mut rx) = mpsc::channel(32);
    state.connections.insert(Uuid::new_v4(), tx);

    if socket.send(Message::Ping(Bytes::default())).await.is_ok() {
        info!("Pinged {who}");
    } else {
        error!("Could not ping {who}");
        return;
    }

    loop {
        tokio::select! {
            Some(msg) = rx.recv() => println!("Got {msg:?}"),
            else => break,
        }
    }

    info!("Sending close to {who}");
    if let Err(err) = socket
        .send(Message::Close(Some(CloseFrame {
            code: ws::close_code::NORMAL,
            reason: Utf8Bytes::from_static("Goodbye"),
        })))
        .await
    {
        error!(?err, "Could not send Close");
    }

    info!("WebSocket context {who} destroyed");
}
