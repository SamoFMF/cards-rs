pub enum TrickPlayResult {
    Continue,
    Marriage,
    Over(usize),
}

#[derive(Debug)]
pub enum HandPlayResult {
    Continue,
    Over(usize), // todo: vec of points? What is player closed stock etc.?
}

pub enum MatchPlayResult {
    Continue,
    Over(usize), // todo: more info - differentiate between hand over vs game over vs neither?
}
