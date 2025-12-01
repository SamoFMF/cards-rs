use crate::PlayerId;
use crate::game::Game;
use crate::room::{Room, RoomId, RoomStatus};
use uuid::Uuid;

pub struct SimpleRoom<G: Game> {
    pub id: RoomId,
    pub game: G,
    pub players: Vec<PlayerId>,
    pub status: RoomStatus,
}

impl<G: Game> Room for SimpleRoom<G> {
    type Game = G;

    fn open(owner: PlayerId) -> Self {
        Self {
            id: RoomId(Uuid::new_v4()),
            game: G::new(),
            players: vec![owner],
            status: RoomStatus::Waiting,
        }
    }

    fn close(self) {
        // Do nothing
    }

    fn id(&self) -> RoomId {
        self.id
    }

    fn join(&mut self, player: PlayerId) -> bool {
        if self.players.len() < self.game.metadata().capacity && !self.players.contains(&player) {
            self.players.push(player);
            true
        } else {
            false
        }
    }

    fn leave(&mut self, player: PlayerId) -> bool {
        if let Some(idx) = self.players.iter().position(|p| p == &player) {
            self.players.swap_remove(idx);
            true
        } else {
            false
        }
    }

    fn status(&self) -> RoomStatus {
        self.status
    }

    fn update_status(&mut self, status: RoomStatus) {
        self.status = status;
    }

    fn game(&self) -> &Self::Game {
        &self.game
    }

    fn game_mut(&mut self) -> &mut Self::Game {
        &mut self.game
    }
}
