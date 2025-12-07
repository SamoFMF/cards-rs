use crate::service::actor::player::PlayerActor;
use crate::state::AppState;
use axum::extract::{ConnectInfo, State, WebSocketUpgrade};
use axum::response::IntoResponse;
use cards_core::room::Room;
use std::net::SocketAddr;
use std::sync::Arc;
use tracing::info;
use cards_core::game::Game;

#[tracing::instrument(skip(state))]
pub async fn handler<R: Room, G: Game>(
    ws: WebSocketUpgrade,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<Arc<AppState<G>>>,
) -> impl IntoResponse {
    info!("{addr} connected");
    ws.on_upgrade(move |socket| {
        let actor = PlayerActor::new(socket, addr, state);
        actor.run()
    })
}
