use crate::request::auth::AuthRequest;
use crate::request::lobby::LobbyRequest;
use crate::response::auth::AuthResponse;
use crate::response::lobby::LobbyResponse;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub enum ClientMessage<T> {
    Auth(AuthRequest),
    Lobby(LobbyRequest),
    Game(T),
}

#[derive(Serialize, Deserialize)]
pub enum ServerMessage<T> {
    Auth(AuthResponse),
    Lobby(LobbyResponse),
    Game(T),
}
