use sqlx::SqlitePool;
use std::collections::{HashMap, HashSet};
use tokio::sync::{Mutex, broadcast};

pub struct Room {
    pub tx: broadcast::Sender<String>,
    pub online_users: HashSet<String>,
    pub messages: Vec<String>,
}

pub struct AppState {
    pub rooms: Mutex<HashMap<String, Room>>,
    pub jwt_secret: String,
    pub db: SqlitePool,
}
