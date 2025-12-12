use cards_core::PlayerId;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum GameResponse<M> {
    Played(PlayerId, M),
}
