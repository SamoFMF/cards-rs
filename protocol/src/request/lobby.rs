use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum LobbyRequest {
    CreateRoom,
    JoinRoom(Uuid),
    LeaveRoom(Uuid),
    CloseRoom(Uuid),
}
