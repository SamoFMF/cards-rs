use crate::request::lobby::LobbyRequest;
use crate::request::room::RoomRequest;
use crate::response::lobby::LobbyResponse;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum ClientMessage<T> {
    Lobby(LobbyRequest),
    Room(RoomRequest),
    Game(T),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum ServerMessage<T> {
    Lobby(LobbyResponse),
    Game(T),
}
