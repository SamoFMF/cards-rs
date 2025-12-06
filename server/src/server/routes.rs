use crate::api::{room, websocket};
use crate::state::AppState;
use axum::Router;
use axum::routing::{any, get};
use cards_core::room::Room;
use std::sync::Arc;
use tower_http::trace::{DefaultOnRequest, DefaultOnResponse, TraceLayer};

pub fn server_routes<R: Room>(state: Arc<AppState>) -> Router {
    Router::new()
        .nest("/ws", websocket_routes::<R>(Arc::clone(&state)))
        .nest("/api/v1", rest_routes(state))
        .layer(
            TraceLayer::new_for_http()
                .on_request(DefaultOnRequest::new().level(tracing::Level::INFO))
                .on_response(DefaultOnResponse::new().level(tracing::Level::INFO)),
        )
}

fn websocket_routes<R: Room>(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/", any(websocket::handler::<R>))
        .with_state(state)
}

fn rest_routes(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/room", get(room::list_rooms))
        .with_state(state)
}
