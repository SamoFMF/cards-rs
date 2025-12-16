use crate::PlayerId;

#[derive(Copy, Clone, Debug)]
pub enum Audience {
    Everyone,
    Player(PlayerId),
    Server,
}
