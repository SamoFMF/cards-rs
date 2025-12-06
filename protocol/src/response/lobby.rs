use serde::{Deserialize, Serialize};
use cards_core::room::RoomSummary;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum LobbyResponse {
    RoomOpened(RoomSummary),
    RoomClosed(RoomSummary),
}
