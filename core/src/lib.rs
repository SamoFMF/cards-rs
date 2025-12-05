use serde::Serialize;
use uuid::Uuid;

pub mod game;
pub mod lobby;
pub mod room;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct PlayerId(pub Uuid);
