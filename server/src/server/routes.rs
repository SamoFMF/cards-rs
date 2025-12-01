use crate::api::websocket;
use crate::state::AppState;
use axum::Router;
use axum::routing::any;
use std::sync::Arc;
use tower_http::trace::{DefaultOnRequest, DefaultOnResponse, TraceLayer};

pub fn server_routes(state: Arc<AppState>) -> Router {
    Router::new()
        .nest("/ws", websocket_routes(state))
        .nest("/api/v1", rest_routes())
        .layer(
            TraceLayer::new_for_http()
                .on_request(DefaultOnRequest::new().level(tracing::Level::INFO))
                .on_response(DefaultOnResponse::new().level(tracing::Level::INFO)),
        )
}

fn websocket_routes(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/", any(websocket::handler))
        .with_state(state)
}

fn rest_routes() -> Router {
    Router::new() // todo
}
