use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub mod actor;
pub mod websocket;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ConnectionId(pub Uuid);
