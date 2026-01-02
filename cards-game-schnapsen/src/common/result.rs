use std::fmt::Debug;

#[derive(Debug)]
pub struct SchnapsenResult<E, O> {
    pub outcome: O,
    pub events: Vec<E>,
}
