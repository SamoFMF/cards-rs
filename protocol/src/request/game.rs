use cards_core::room::RoomId;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameRequest<M> {
    pub room_id: RoomId,
    #[serde(flatten)]
    pub request: GameRoomRequest<M>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum GameRoomRequest<M> {
    Play(M),
}
