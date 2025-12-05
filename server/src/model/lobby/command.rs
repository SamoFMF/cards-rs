use cards_core::{
    PlayerId,
    room::{RoomId, RoomSummary},
};
use tokio::sync::oneshot;

pub struct LobbyCommand {
    pub player_id: PlayerId,
    pub action: LobbyAction,
}

pub enum LobbyAction {
    CreateRoom,
    JoinRoom(RoomId),
    LeaveRoom(RoomId),
    CloseRoom(RoomId),
    ListRooms(oneshot::Sender<Vec<RoomSummary>>),
}
