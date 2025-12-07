use tokio::sync::oneshot;
use cards_core::game::GameMetadata;
use cards_core::PlayerId;

pub enum RoomCommand<S, M> {
    Game(GameCommand<S, M>),
}

pub enum GameCommand<S, M> {
    Metadata(oneshot::Sender<GameMetadata>),
    Snapshot(oneshot::Sender<S>),
    Play(PlayerId, M),
}
