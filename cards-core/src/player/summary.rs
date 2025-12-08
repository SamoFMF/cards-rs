use crate::PlayerId;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlayerSummary {
    pub id: PlayerId,
}
