use crate::PlayerId;
use crate::room::RoomStatus;

pub enum RoomCommand {
    Close(PlayerId),
    Join(PlayerId),
    Leave(PlayerId),
    UpdateStatus(RoomStatus),
}
