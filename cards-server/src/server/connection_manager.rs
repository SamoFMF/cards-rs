use crate::connection::ConnectionId;
use cards_core::PlayerId;
use cards_protocol::message::ServerMessage;
use dashmap::DashMap;
use std::collections::HashSet;
use tokio::sync::mpsc;

pub struct ConnectionManager<M> {
    connections: DashMap<ConnectionId, mpsc::UnboundedSender<ServerMessage<M>>>,
    topics: DashMap<String, HashSet<ConnectionId>>,
    players: DashMap<PlayerId, HashSet<ConnectionId>>,
    connection_meta: DashMap<ConnectionId, ConnectionMeta>,
}

pub struct ConnectionMeta {
    player: PlayerId,
    subscriptions: HashSet<String>,
}

impl<M> Default for ConnectionManager<M> {
    fn default() -> Self {
        Self {
            connections: Default::default(),
            topics: Default::default(),
            players: Default::default(),
            connection_meta: Default::default(),
        }
    }
}

impl<M: Clone> ConnectionManager<M> {
    pub fn connect(
        &self,
        player: PlayerId,
        conn: ConnectionId,
        tx: mpsc::UnboundedSender<ServerMessage<M>>,
    ) {
        self.connections.insert(conn, tx);
        self.players.entry(player).or_default().insert(conn);

        let meta = ConnectionMeta {
            player,
            subscriptions: HashSet::new(),
        };
        self.connection_meta.insert(conn, meta);
    }

    pub fn disconnect(&self, conn: &ConnectionId) {
        self.connections.remove(conn);

        if let Some((_, meta)) = self.connection_meta.remove(conn) {
            if let Some(mut player_connections) = self.players.get_mut(&meta.player) {
                player_connections.remove(conn);

                if player_connections.is_empty() {
                    drop(player_connections);
                    self.players.remove(&meta.player);
                }
            }

            for topic in meta.subscriptions {
                self.unsubscribe(&topic, conn);
            }
        }
    }

    pub fn add_topic(&self, topic: String) {
        self.topics.insert(topic, HashSet::new());
    }

    pub fn remove_topic(&self, topic: &str) {
        self.topics.remove(topic);
    }

    pub fn subscribe(&self, topic: &str, conn: ConnectionId) {
        self.topics.get_mut(topic).unwrap().insert(conn);
    }

    pub fn unsubscribe(&self, topic: &str, conn: &ConnectionId) {
        self.topics.get_mut(topic).unwrap().remove(conn);
    }

    pub fn send_to_conn(&self, conn: &ConnectionId, msg: ServerMessage<M>) {
        if let Some(tx) = self.connections.get(conn) {
            tx.send(msg).unwrap();
        }
    }

    pub fn send_to_topic(&self, topic: &str, msg: ServerMessage<M>) {
        if let Some(topic) = self.topics.get(topic) {
            topic.iter().for_each(|conn| {
                self.send_to_conn(conn, msg.clone());
            })
        }
    }

    pub fn send_to_topic_player(&self, topic: &str, player: &PlayerId, msg: ServerMessage<M>) {
        if let Some((player, topic)) = self.players.get(player).zip(self.topics.get(topic)) {
            for conn in player.intersection(&topic) {
                self.send_to_conn(conn, msg.clone());
            }
        }
    }
}
