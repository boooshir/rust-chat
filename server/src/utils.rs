use std::collections::HashSet;

use crate::{
    message::ServerMessage,
    state::{AppState, Room},
};
use chrono::Utc;
use tokio::sync::broadcast;

pub async fn get_or_create_room(state: &AppState, room_id: &str) -> broadcast::Sender<String> {
    let mut rooms = state.rooms.lock().await;

    if let Some(room) = rooms.get(room_id) {
        return room.tx.clone();
    }

    // create new room
    let (tx, _rx) = broadcast::channel(100);
    rooms.insert(
        room_id.to_string(),
        Room {
            tx: tx.clone(),
            online_users: HashSet::new(),
        },
    );
    tx
}

// pub async fn save_message(
//     state: &AppState,
//     room_id: &str,
//     user_id: i64,
//     username: &str,
//     content: String,
// ) {
//     let timestamp = now_timestamp();
//     // save to database
//
//     let _ = sqlx::query(
//         "INSERT INTO messages (room_id, user_id, username, content, created_at) VALUES (?,?,?,?,?)",
//     )
//     .bind(room_id)
//     .bind(user_id)
//     .bind(&username)
//     .bind(&content)
//     .bind(&timestamp)
//     .execute(&state.db)
//     .await;
//     // keep only last 50 messages per room in DB
//     let _ = sqlx::query(
//         r#"
//         DELETE FROM messages
//         WHERE room_id = ?
//             AND id NOT IN (
//                 SELECT id FROM messages
//                 WHERE room_id = ?
//                 ORDER BY id DESC
//                 LIMIT 50
//             )
//         "#,
//     )
//     .bind(room_id)
//     .bind(room_id)
//     .execute(&state.db)
//     .await;
//
//     let mut rooms = state.rooms.lock().await;
//     //
//     //     if let Some(room) = rooms.get_mut(room_id) {
//     //         room.messages.push(message_json.to_string());
//     //
//     //         // keep only the last 50 messages
//     //         if room.messages.len() > 50 {
//     //             let excess = room.messages.len() - 50;
//     //             room.messages.drain(0..excess);
//     //         }
//     //     }
//
//     // 3. Delete messages older than 7 days (all rooms)
//     let _ = sqlx::query(
//         r#"
//         DELETE FROM messages
//         WHERE created_at < datetime('now','-7 days')
//         "#,
//     )
//     .execute(&state.db)
//     .await;
// }

pub async fn broadcast_online_users(
    state: &AppState,
    room_id: &str,
    tx: &broadcast::Sender<String>,
) {
    let users = {
        let rooms = state.rooms.lock().await;
        if let Some(room) = rooms.get(room_id) {
            let mut list: Vec<String> = room.online_users.iter().cloned().collect();
            list.sort();
            list
        } else {
            vec![]
        }
        // let guard = state.online_users.lock().await;
        // let mut list: Vec<String> = guard.iter().cloned().collect();
        // list.sort();
        // list
    };
    let msg = ServerMessage::OnlineUsers { users };
    if let Ok(json) = serde_json::to_string(&msg) {
        let _ = tx.send(json);
    }
}

pub fn now_timestamp() -> String {
    Utc::now().to_rfc3339()
}
