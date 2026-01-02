pub trait ApplyEvent<E> {
    fn apply_event(&mut self, event: &E);
}
