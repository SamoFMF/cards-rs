use cards_core::PlayerId;

pub enum RoomEvent {
    Close(PlayerId),
    Join(PlayerId),
    Leave(PlayerId),
    StartGame(PlayerId),
}
