use crate::server::state::AppState;
use crate::{connection, game, player, room};
use axum::Router;
use axum::http::HeaderValue;
use axum::routing::{any, get};
use cards_core::game::Game;
use cards_core::room::Room;
use std::sync::Arc;
use tower_http::cors;
use tower_http::trace::{DefaultOnRequest, DefaultOnResponse, TraceLayer};

pub fn server_routes<R: Room, G: Game>(state: Arc<AppState<G>>) -> Router {
    Router::new()
        .nest("/ws", websocket_routes::<R, G>(Arc::clone(&state)))
        .nest("/api/v1", rest_routes(state))
        .layer(
            TraceLayer::new_for_http()
                .on_request(DefaultOnRequest::new().level(tracing::Level::INFO))
                .on_response(DefaultOnResponse::new().level(tracing::Level::INFO)),
        )
        .layer(cors_layer())
}

fn websocket_routes<R: Room, G: Game>(state: Arc<AppState<G>>) -> Router {
    Router::new()
        .route("/{id}", any(connection::websocket::handler::<R, G>))
        .with_state(state)
}

fn rest_routes<G: Game>(state: Arc<AppState<G>>) -> Router {
    Router::new()
        .route("/room", get(room::api::get_rooms))
        .route("/room/{id}/cards-game", get(game::api::get_snapshot))
        .route(
            "/room/{id}/cards-game/metadata",
            get(game::api::get_metadata),
        )
        .route("/player", get(player::api::get_players))
        .route("/player/{id}", get(player::api::get_player))
        .with_state(state)
}

// todo: configurable
fn cors_layer() -> cors::CorsLayer {
    cors::CorsLayer::new()
        .allow_origin("http://localhost:3000".parse::<HeaderValue>().unwrap())
        .allow_methods(cors::Any)
        .allow_headers(cors::Any)
}
