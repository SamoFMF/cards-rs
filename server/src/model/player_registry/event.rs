use cards_core::player::summary::PlayerSummary;

pub enum PlayerRegistryEvent {
    Register(PlayerSummary),
    Update(PlayerSummary),
}
