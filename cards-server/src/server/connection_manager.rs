use cards_core::PlayerId;
use cards_protocol::message::ServerMessage;
use dashmap::DashMap;
use std::collections::HashSet;
use tokio::sync::mpsc;

pub struct ConnectionManager<M> {
    connections: DashMap<PlayerId, mpsc::UnboundedSender<ServerMessage<M>>>,
    topics: DashMap<String, HashSet<PlayerId>>,
}

impl<M> Default for ConnectionManager<M> {
    fn default() -> Self {
        Self {
            connections: Default::default(),
            topics: Default::default(),
        }
    }
}

impl<M: Clone> ConnectionManager<M> {
    pub fn connect(&self, player_id: PlayerId, tx: mpsc::UnboundedSender<ServerMessage<M>>) {
        self.connections.insert(player_id, tx);
    }

    pub fn disconnect(&self, player_id: &PlayerId) {
        self.connections.remove(player_id);
    }

    pub fn add_topic(&self, topic: String) {
        self.topics.insert(topic, HashSet::new());
    }

    pub fn remove_topic(&self, topic: &str) {
        self.topics.remove(topic);
    }

    pub fn subscribe(&self, topic: &str, player: PlayerId) {
        self.topics.get_mut(topic).unwrap().insert(player);
    }

    pub fn unsubscribe(&self, topic: &str, player: &PlayerId) {
        self.topics.get_mut(topic).unwrap().remove(player);
    }

    pub fn send_to_player(&self, player: &PlayerId, msg: ServerMessage<M>) {
        if let Some(tx) = self.connections.get(player) {
            tx.send(msg).unwrap();
        }
    }

    pub fn send_to_topic(&self, topic: &str, msg: ServerMessage<M>) {
        if let Some(topic) = self.topics.get(topic) {
            topic.iter().for_each(|player| {
                self.send_to_player(player, msg.clone());
            })
        }
    }

    pub fn send_to_topic_player(&self, topic: &str, player: &PlayerId, msg: ServerMessage<M>) {
        if let Some(topic) = self.topics.get(topic) {
            if topic.contains(player) {
                self.send_to_player(player, msg);
            }
        }
    }
}
