use serde::{Deserialize, Serialize};
use crate::PlayerId;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlayerSummary {
    pub id: PlayerId,
}