use cards_core::room::RoomId;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum RoomRequest {
    Create,
    Join(RoomId),
    Leave(RoomId),
    Close(RoomId),
    Start(RoomId),
}
