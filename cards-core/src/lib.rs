use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub mod audience;
pub mod game;
pub mod lobby;
pub mod player;
pub mod room;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PlayerId(pub Uuid);
