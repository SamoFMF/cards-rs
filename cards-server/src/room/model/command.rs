use crate::game::model::command::GameCommand;

pub enum RoomCommand<S, M> {
    Game(GameCommand<S, M>),
}
