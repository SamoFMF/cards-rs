use std::marker::PhantomData;

use crate::card::Card;
use crate::r#move::Move;

pub mod round;
pub mod trick;

#[derive(Debug)]
pub struct SchnapsenError<C: Card, M: Move<C>>(M, PhantomData<C>);

impl<C: Card, M: Move<C>> From<M> for SchnapsenError<C, M> {
    fn from(r#move: M) -> Self {
        Self(r#move, PhantomData)
    }
}
