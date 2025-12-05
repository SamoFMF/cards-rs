use crate::request::auth::AuthRequest;
use crate::request::lobby::LobbyRequest;
use crate::response::auth::AuthResponse;
use crate::response::lobby::LobbyResponse;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum ClientMessage<T> {
    Auth(AuthRequest),
    Lobby(LobbyRequest),
    Game(T),
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum ServerMessage<T, R> {
    Auth(AuthResponse),
    Lobby(LobbyResponse<R>),
    Game(T),
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn foo() {
        let x: ClientMessage<()> = ClientMessage::Lobby(LobbyRequest::JoinRoom(Uuid::new_v4()));
        println!("{}", serde_json::to_string(&x).unwrap());
    }
}
