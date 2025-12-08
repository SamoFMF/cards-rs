use cards_core::PlayerId;
use cards_core::game::GameMetadata;
use tokio::sync::oneshot;

pub enum RoomCommand<S, M> {
    Game(GameCommand<S, M>),
}

pub enum GameCommand<S, M> {
    Metadata(oneshot::Sender<GameMetadata>),
    Snapshot(oneshot::Sender<S>),
    Play(PlayerId, M),
}
