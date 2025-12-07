use crate::api::{game, player, room, websocket};
use crate::state::AppState;
use axum::routing::{any, get};
use axum::Router;
use cards_core::room::Room;
use std::sync::Arc;
use tower_http::trace::{DefaultOnRequest, DefaultOnResponse, TraceLayer};
use cards_core::game::Game;

pub fn server_routes<R: Room, G: Game>(state: Arc<AppState<G>>) -> Router {
    Router::new()
        .nest("/ws", websocket_routes::<R, G>(Arc::clone(&state)))
        .nest("/api/v1", rest_routes(state))
        .layer(
            TraceLayer::new_for_http()
                .on_request(DefaultOnRequest::new().level(tracing::Level::INFO))
                .on_response(DefaultOnResponse::new().level(tracing::Level::INFO)),
        )
}

fn websocket_routes<R: Room, G: Game>(state: Arc<AppState<G>>) -> Router {
    Router::new()
        .route("/", any(websocket::handler::<R, G>))
        .with_state(state)
}

fn rest_routes<G: Game>(state: Arc<AppState<G>>) -> Router {
    Router::new()
        .route("/room", get(room::get_rooms))
        .route("/room/{id}/game", get(game::get_snapshot))
        .route("/room/{id}/game/metadata", get(game::get_metadata))
        .route("/player", get(player::get_players))
        .route("/player/{id}", get(player::get_player))
        .with_state(state)
}
