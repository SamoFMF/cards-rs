use crate::PlayerId;

#[derive(Copy, Clone, Debug)]
pub enum Audience {
    Everyone,
    Only(PlayerId),
    Not(PlayerId),
}

#[derive(Copy, Clone, Debug)]
pub struct TargetedEvent<E> {
    pub audience: Audience,
    pub event: E,
}
