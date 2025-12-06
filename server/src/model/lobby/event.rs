use cards_core::room::RoomId;
use cards_core::room::RoomSummary;

pub enum LobbyEvent {
    UpdateRoom(RoomSummary),
    CloseRoom(RoomId),
}
