use cards_core::{PlayerId, room::RoomStatus};

pub enum RoomEvent {
    Close(PlayerId),
    Join(PlayerId),
    Leave(PlayerId),
    UpdateStatus(RoomStatus),
}
