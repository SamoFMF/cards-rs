use cards_core::PlayerId;
use cards_core::room::RoomId;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum GameResponse<E> {
    Started {
        room_id: RoomId,
        players: Vec<PlayerId>,
    },
    Event(E),
}
