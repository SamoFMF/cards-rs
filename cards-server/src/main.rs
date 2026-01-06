use self::server::state::AppState;
use crate::schnapsen::game::SchnapsenGame;
use cards_core::lobby::simple::SimpleLobby;
use lobby::actor::LobbyActor;
use lobby::state::LobbyState;
use player_registry::actor::PlayerRegistryActor;
use player_registry::state::PlayerRegistryState;
use room::simple::SimpleRoom;
use server::routes;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::mpsc;
use tracing::info;

mod connection;
mod game;
mod lobby;
mod player;
mod player_registry;
mod room;
mod schnapsen;
mod server;

type Room = SimpleRoom<SchnapsenGame>;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let (lobby_command_tx, lobby_command_rx) = mpsc::channel(32);
    let (lobby_event_tx, lobby_event_rx) = mpsc::channel(32);
    let lobby_state = LobbyState {
        command_tx: lobby_command_tx,
        event_tx: lobby_event_tx,
    };

    let (player_command_tx, player_command_rx) = mpsc::channel(32);
    let (player_event_tx, player_event_rx) = mpsc::channel(32);
    let player_state = PlayerRegistryState {
        command_tx: player_command_tx,
        event_tx: player_event_tx,
    };

    let state = Arc::new(AppState::new(lobby_state, player_state));

    let lobby = SimpleLobby::default();
    let lobby = LobbyActor::new(lobby, Arc::clone(&state), lobby_command_rx, lobby_event_rx);
    tokio::spawn(lobby.run::<Room>());

    let player_registry =
        PlayerRegistryActor::new(Arc::clone(&state), player_command_rx, player_event_rx);
    tokio::spawn(player_registry.run());

    let app = routes::server_routes::<Room, SchnapsenGame>(state);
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
