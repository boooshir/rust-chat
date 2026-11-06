use axum::extract::ws::{Message, WebSocket};
use futures_util::{SinkExt, StreamExt};
use std::sync::Arc;

use crate::{
    message::{ClientMessage, ServerMessage},
    state::AppState,
    utils::{broadcast_online_users, get_or_create_room, now_timestamp, save_message},
};

pub async fn handle_socket(
    socket: WebSocket,
    state: Arc<AppState>,
    room_id: String,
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
        let rows = sqlx::query_as::<_, (String,)>(
            r#"
            SELECT message_json FROM messages
            WHERE room_id = ?
            ORDER BY id ASC
            LIMIT 50
            "#,
        )
        .bind(&room_id)
        .fetch_all(&state.db)
        .await
        .unwrap_or_default();

        for (msg,) in rows {
            if sender.send(Message::Text(msg.into())).await.is_err() {
                return;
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
                            let chat_msg = ServerMessage::Chat {
                                username: username.clone(),
                                content,
                                timestamp: now_timestamp(),
                            };
                            if let Ok(json) = serde_json::to_string(&chat_msg) {
                                let _ = tx.send(json.clone());
                                save_message(&state, &room_id, &json).await;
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
