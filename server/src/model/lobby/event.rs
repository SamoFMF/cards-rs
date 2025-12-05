use cards_core::{PlayerId, room::RoomId};

pub enum LobbyEvent {
    JoinRoom(PlayerId, RoomId),
    LeaveRoom(PlayerId, RoomId),
    CloseRoom(RoomId),
}
