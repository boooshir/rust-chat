use axum::extract::ws::{Message, WebSocket};
use futures_util::{SinkExt, StreamExt};
use std::sync::Arc;

use crate::{
    message::{ClientMessage, ServerMessage},
    state::AppState,
    utils::{broadcast_online_users, get_or_create_room, now_timestamp},
};

pub async fn handle_socket(
    socket: WebSocket,
    state: Arc<AppState>,
    room_id: String,
    user_id: i64,
    username: String,
) {
    let (mut sender, mut receiver) = socket.split();

    let tx = get_or_create_room(&state, &room_id).await;
    let mut rx = tx.subscribe();
    // =====================
    // 1. Add user to room + send history
    // =====================
    let is_new_user = {
        let mut rooms = state.rooms.lock().await;
        if let Some(room) = rooms.get_mut(&room_id) {
            room.online_users.insert(username.clone())
        } else {
            false
        }
    };

    // Send message history only to this client
    {
        let rows = sqlx::query_as::<_, (i64, String, String, String, Option<String>, i64)>(
            r#"
            SELECT id, username, content, created_at, updated_at, is_deleted
            FROM messages
            WHERE room_id = ?
            ORDER BY id ASC
            LIMIT 50
            "#,
        )
        .bind(&room_id)
        .fetch_all(&state.db)
        .await
        .unwrap_or_default();

        for (id, username, content, created_at, updated_at, is_deleted) in rows {
            if is_deleted == 1 {
                let msg = ServerMessage::MessageDeleted { id: id.to_string() };
                if let Ok(json) = serde_json::to_string(&msg) {
                    let _ = sender.send(Message::Text(json.into())).await;
                }
                continue;
            }
            let chat_msg = ServerMessage::Chat {
                id,
                username,
                content,
                timestamp: updated_at.clone().unwrap_or(created_at),
                edited: updated_at.is_some(),
            };

            if let Ok(json) = serde_json::to_string(&chat_msg) {
                let _ = sender.send(Message::Text(json.into())).await;
            }
        }
    }

    // Announce join (only if new)
    if is_new_user {
        let system_msg = ServerMessage::System {
            content: format!("{} joined the room", username.clone()),
            timestamp: now_timestamp(),
        };
        if let Ok(json) = serde_json::to_string(&system_msg) {
            let _ = tx.send(json.clone());
            // don't save to database
        }
    };
    // Broadcast current online users
    broadcast_online_users(&state, &room_id, &tx).await;

    // ===========================
    // 2. Forward broadcast messages -> this client
    // ===========================
    let mut send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            if sender.send(Message::Text(msg.into())).await.is_err() {
                break;
            }
        }
    });
    // ===========================
    // 3. Receive message from client
    // ===========================

    let mut recv_task = tokio::spawn({
        let state = state.clone();
        let room_id = room_id.clone();
        let tx = tx.clone();
        async move {
            while let Some(Ok(Message::Text(text))) = receiver.next().await {
                if let Ok(client_msg) = serde_json::from_str::<ClientMessage>(&text) {
                    match client_msg {
                        ClientMessage::Chat { content } => {
                            let timestamp = now_timestamp();
                            let result = sqlx::query(
                                   r#"INSERT INTO messages (room_id, user_id, username, content, created_at) VALUES (?,?,?,?,?)"#,
                               )
                               .bind(&room_id)
                               .bind(user_id)
                               .bind(&username)
                               .bind(&content)
                               .bind(&timestamp)
                               .execute(&state.db)
                               .await;
                            match result {
                                Ok(result) => {
                                    let message_id = result.last_insert_rowid();
                                    // Keep only last 50 messages in this room
                                    let _ = sqlx::query(
                                        r#"
                                        DELETE FROM messages
                                        WHERE room_id = ?
                                            AND id NOT IN (
                                                SELECT id FROM messages
                                                WHERE room_id = ?
                                                ORDER BY id DESC
                                                LIMIT 50
                                            )
                                        "#,
                                    )
                                    .bind(&room_id)
                                    .bind(&room_id)
                                    .execute(&state.db)
                                    .await;

                                    // Optional: delete messages older than 7 days
                                    let _ = sqlx::query(
                                        r#"
                                        DELETE FROM messages
                                        WHERE created_at < datetime('now', '-7 days')
                                        "#,
                                    )
                                    .execute(&state.db)
                                    .await;

                                    let chat_msg = ServerMessage::Chat {
                                        id: message_id,
                                        username: username.clone(),
                                        content: content.clone(),
                                        timestamp: now_timestamp(),
                                        edited: false,
                                    };
                                    if let Ok(json) = serde_json::to_string(&chat_msg) {
                                        let _ = tx.send(json);
                                    }
                                }
                                Err(err) => {
                                    eprint!("Failed to save message: {err}");
                                    let error_msg = ServerMessage::Error {
                                        content: "Failed to send message".to_string(),
                                    };

                                    if let Ok(json) = serde_json::to_string(&error_msg) {
                                        let _ = tx.send(json);
                                    }
                                }
                            }
                        }
                        ClientMessage::Typing {} => {
                            let typing_msg = ServerMessage::Typing {
                                username: username.clone(),
                            };

                            if let Ok(json) = serde_json::to_string(&typing_msg) {
                                let _ = tx.send(json);
                            }
                        }
                        ClientMessage::EditMessage { id, content } => {
                            let Ok(message_id) = id.parse::<i64>() else {
                                eprintln!("Invalid message id: {id}");
                                return;
                            };
                            println!("input id : {}", id);
                            let content = content.trim().to_string();
                            if content.is_empty() {
                                return;
                            }
                            // only owner can edit
                            let result = sqlx::query(
                                r#"
                                UPDATE messages
                                SET content = ?, updated_at = ?, is_deleted = 0
                                WHERE id = ? AND room_id = ? AND user_id = ? AND is_deleted = 0
                                "#,
                            )
                            .bind(&content)
                            .bind(now_timestamp())
                            .bind(&message_id)
                            .bind(&room_id)
                            .bind(user_id)
                            .execute(&state.db)
                            .await;

                            match result {
                                Ok(res) if res.rows_affected() == 1 => {
                                    let msg = ServerMessage::MessageUpdated {
                                        id: message_id.to_string(), // send string back to client
                                        content,
                                        timestamp: now_timestamp(),
                                    };
                                    if let Ok(json) = serde_json::to_string(&msg) {
                                        let _ = tx.send(json);
                                    }
                                }
                                Ok(_) => {
                                    eprintln!("Edit ignored (not owner or not found)");
                                }
                                Err(err) => {
                                    eprintln!("Edit failed: {err}");
                                }
                            }
                        }
                        ClientMessage::DeleteMessage { id } => {
                            let Ok(message_id) = id.parse::<i64>() else {
                                eprintln!("Invalid message id: {id}");
                                return;
                            };
                            let result = sqlx::query(
                                r#"
                                UPDATE messages
                                SET is_deleted = 1, content = '', updated_at = ?
                                WHERE id = ? AND room_id = ? AND user_id = ? AND is_deleted = 0
                                "#,
                            )
                            .bind(now_timestamp())
                            .bind(&message_id)
                            .bind(&room_id)
                            .bind(user_id)
                            .execute(&state.db)
                            .await;

                            match result {
                                Ok(result) => {
                                    if result.rows_affected() == 1 {
                                        let msg = ServerMessage::MessageDeleted {
                                            id: message_id.to_string(),
                                        };
                                        if let Ok(json) = serde_json::to_string(&msg) {
                                            let _ = tx.send(json);
                                        }
                                    }
                                }
                                Err(err) => {
                                    // log it to the server
                                    eprint!("Failed to save edit message: {err}");
                                    // tell this room
                                    let error_msg = ServerMessage::Error {
                                        content: "Failed to edit message".to_string(),
                                    };

                                    if let Ok(json) = serde_json::to_string(&error_msg) {
                                        let _ = tx.send(json);
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            // ===========================
            // 4. User left
            // ===========================
            {
                let mut rooms = state.rooms.lock().await;
                if let Some(room) = rooms.get_mut(&room_id) {
                    room.online_users.remove(&username);
                }
                // let mut users = state.online_users.lock().await;
                // users.remove(&name);
            }
            let system_msg = ServerMessage::System {
                content: format!("{} left the room", username.clone()),
                timestamp: now_timestamp(),
            };

            if let Ok(json) = serde_json::to_string(&system_msg) {
                let _ = tx.send(json.clone());
                // don't save to the database
            }

            // broadcast updated online list
            broadcast_online_users(&state, &room_id, &tx).await;
        }
    });

    tokio::select! {
        _ = &mut send_task => recv_task.abort(),
        _ = &mut recv_task => send_task.abort(),
    }
}
