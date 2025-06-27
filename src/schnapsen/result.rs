pub enum TrickPlayResult {
    Continue,
    NextPlayer,
    Marriage,
    Over(usize),
}

#[derive(Debug)]
pub enum RoundPlayResult {
    Continue,
    Over(usize), // todo: vec of points? What is player closed stock etc.?
}

pub enum MatchPlayResult {
    Continue,
    Over(usize), // todo: more info - differentiate between round over vs game over vs neither?
}
