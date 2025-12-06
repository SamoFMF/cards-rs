use cards_core::room::RoomId;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum LobbyRequest {
    CreateRoom,
    JoinRoom(RoomId),
    LeaveRoom(RoomId),
    CloseRoom(RoomId),
}
