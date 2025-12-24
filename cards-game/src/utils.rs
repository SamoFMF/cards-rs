pub fn get_next_player(current_player: usize, player_count: usize) -> usize {
    (current_player + 1) % player_count
}
