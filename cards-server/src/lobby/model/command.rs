use crate::connection::ConnectionId;
use cards_core::{
    PlayerId,
    room::{RoomId, RoomSummary},
};
use tokio::sync::oneshot;

pub struct LobbyCommand {
    pub player_id: PlayerId, // todo: list rooms does not need player id?
    pub action: LobbyAction,
}

pub enum LobbyAction {
    Join(ConnectionId),
    Leave(ConnectionId),

    // todo: consider:
    //  - wrapping these room-specific variants together
    //  - separating into its own enum & using dispatcher / directly sending to RoomActor
    CreateRoom,
    JoinRoom(RoomId),
    LeaveRoom(RoomId),
    CloseRoom(RoomId),
    StartRoom(RoomId),
    ListRooms(oneshot::Sender<Vec<RoomSummary>>),
}
