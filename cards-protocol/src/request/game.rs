use cards_core::game::GameId;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameRequest<M> {
    pub game_id: GameId,
    #[serde(flatten)]
    pub request: GameRoomRequest<M>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum GameRoomRequest<M> {
    Connect,
    Play(M),
}
