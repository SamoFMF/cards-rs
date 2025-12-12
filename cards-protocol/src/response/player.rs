use cards_core::player::summary::PlayerSummary;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum PlayerResponse {
    Add(PlayerSummary),
    Get(Option<PlayerSummary>),
    GetAll(Vec<PlayerSummary>),
}
