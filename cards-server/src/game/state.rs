use crate::game::model::command::GameCommand;
use tokio::sync::mpsc;

pub struct GameSenders<S, M> {
    pub command_tx: mpsc::Sender<GameCommand<S, M>>,
}
