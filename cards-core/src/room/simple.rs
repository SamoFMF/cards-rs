use crate::PlayerId;
use crate::game::Game;
use crate::room::{Room, RoomId, RoomStatus};
use uuid::Uuid;

#[derive(Clone, Debug)]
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

    fn close(&mut self, player_id: Option<PlayerId>) -> bool {
        if let Some(player_id) = player_id {
            self.owner() == player_id
        } else {
            self.players.is_empty()
        }
    }

    fn id(&self) -> RoomId {
        self.id
    }

    fn owner(&self) -> PlayerId {
        self.players[0]
    }

    fn num_players(&self) -> usize {
        self.players.len()
    }

    fn status(&self) -> RoomStatus {
        self.status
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
