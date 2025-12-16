use crate::request::game::GameRequest;
use crate::request::lobby::LobbyRequest;
use crate::request::room::RoomRequest;
use crate::response::game::GameResponse;
use crate::response::lobby::LobbyResponse;
use crate::response::player::PlayerResponse;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum ClientMessage<M> {
    Lobby(LobbyRequest),
    Room(RoomRequest),
    Game(GameRequest<M>),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum ServerMessage<E> {
    Lobby(LobbyResponse),
    Player(PlayerResponse),
    Game(GameResponse<E>),
}
