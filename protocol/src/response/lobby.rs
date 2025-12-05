use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum LobbyResponse<R> {
    ListRooms(Vec<R>),
    RoomOpened(R),
    RoomClosed(R),
}
