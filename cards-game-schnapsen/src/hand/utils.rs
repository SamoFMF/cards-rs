use std::hash::{DefaultHasher, Hash, Hasher};

pub fn derive_hand_seed(master_seed: u64, hand_index: usize) -> u64 {
    let mut hasher = DefaultHasher::new();

    master_seed.hash(&mut hasher);
    hand_index.hash(&mut hasher);

    "hand-shuffle".hash(&mut hasher);

    hasher.finish()
}
