use cards_core::room::{RoomId, RoomSummary};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum LobbyResponse {
    AddRoom(RoomSummary),
    UpdateRoom(RoomSummary),
    RemoveRoom(RoomId),
}
