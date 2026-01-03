pub trait EventProjector {
    type Event;
    type Output;

    fn project(&self, events: &[Self::Event]) -> Vec<Self::Output>;
}
