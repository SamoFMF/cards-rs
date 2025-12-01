use dashmap::DashMap;
use uuid::Uuid;

pub struct AppState {
    pub connections: DashMap<Uuid, tokio::sync::mpsc::Sender<()>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            connections: DashMap::new(),
        }
    }
}
