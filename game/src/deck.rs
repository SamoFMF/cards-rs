pub trait Deck {
    fn new() -> Vec<Self>
    where
        Self: Sized;
}
