use crate::connection::ConnectionId;
use cards_core::PlayerId;
use cards_core::game::GameMetadata;
use tokio::sync::oneshot;

pub enum GameCommand<S, M> {
    Connect(ConnectionId),
    Metadata(oneshot::Sender<GameMetadata>),
    Snapshot(oneshot::Sender<S>),
    Play(PlayerId, M),
}
