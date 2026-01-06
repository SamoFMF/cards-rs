use crate::connection::actor::ConnectionActor;
use crate::server::state::AppState;
use axum::extract::{ConnectInfo, Path, State, WebSocketUpgrade};
use axum::response::IntoResponse;
use cards_core::PlayerId;
use cards_core::game::Game;
use cards_core::room::Room;
use std::net::SocketAddr;
use std::sync::Arc;
use tracing::info;
use uuid::Uuid;

#[tracing::instrument(skip(state))]
pub async fn handler<R: Room, G: Game>(
    ws: WebSocketUpgrade,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<Arc<AppState<G>>>,
    Path(player_id): Path<Uuid>,
) -> impl IntoResponse {
    info!("{addr} connected");
    let player_id = PlayerId(player_id);
    ws.on_upgrade(move |socket| {
        let actor = ConnectionActor::new(player_id, socket, addr, state);
        actor.run()
    })
}
