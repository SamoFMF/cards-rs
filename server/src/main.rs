use crate::service::actor::lobby::LobbyActor;
use crate::state::AppState;
use crate::state::lobby::LobbyState;
use cards_core::{game::print::PrintGame, lobby::simple::SimpleLobby, room::simple::SimpleRoom};
use server::routes;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::mpsc;
use tracing::info;

mod api;
mod model;
mod server;
mod service;
mod state;

type Room = SimpleRoom<PrintGame>;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let (command_tx, command_rx) = mpsc::channel(32);
    let (event_tx, event_rx) = mpsc::channel(32);
    let lobby_state = LobbyState {
        command_tx,
        event_tx,
    };

    let state = Arc::new(AppState::new(lobby_state));

    let lobby = SimpleLobby::default();
    let lobby = LobbyActor::new(lobby, Arc::clone(&state), command_rx, event_rx);
    tokio::spawn(lobby.run::<Room>());

    let app = routes::server_routes::<Room>(state);
    let listener = TcpListener::bind("[::]:8080").await.unwrap();
    info!("Listening on {}", listener.local_addr().unwrap());

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(server::shutdown_signal())
    .await
    .unwrap();
}
