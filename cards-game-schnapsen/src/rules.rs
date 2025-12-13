use std::marker::PhantomData;

use cards_game::card::Card;
use cards_game::r#move::Move;

pub mod hand;
pub mod trick;

#[derive(Debug)]
pub struct SchnapsenError<C: Card, M: Move<C>>(M, PhantomData<C>);

impl<C: Card, M: Move<C>> From<M> for SchnapsenError<C, M> {
    fn from(r#move: M) -> Self {
        Self(r#move, PhantomData)
    }
}
