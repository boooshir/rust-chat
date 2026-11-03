use axum::extract::ws::{Message, WebSocket};
use futures_util::{SinkExt, StreamExt};
use std::sync::Arc;

use crate::{
    message::{ClientMessage, ServerMessage},
    state::AppState,
    utils::{broadcast_online_users, get_or_create_room, save_message},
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

    // let username = {
    //     let Some(Ok(Message::Text(text))) = receiver.next().await else {
    //         return;
    //     };
    //
    //     let Ok(client_msg) = serde_json::from_str::<ClientMessage>(&text) else {
    //         let _ = sender
    //             .send(Message::Text(
    //                 serde_json::to_string(&ServerMessage::Error {
    //                     content: "Invalid message format".to_string(),
    //                 })
    //                 .unwrap()
    //                 .into(),
    //             ))
    //             .await;
    //         return;
    //     };
    //     let ClientMessage::Join { token } = client_msg else {
    //         let _ = sender
    //             .send(Message::Text(
    //                 serde_json::to_string(&ServerMessage::Error {
    //                     content: "First message must be a join".to_string(),
    //                 })
    //                 .unwrap()
    //                 .into(),
    //             ))
    //             .await;
    //         return;
    //     };
    //     // verify jwt
    //     let claims = match verify_jwt(&token, &state.jwt_secret) {
    //         Ok(claims) => claims,
    //         Err(_) => {
    //             let _ = sender
    //                 .send(Message::Text(
    //                     serde_json::to_string(&ServerMessage::Error {
    //                         content: "Invalid or expired token".to_string(),
    //                     })
    //                     .unwrap()
    //                     .into(),
    //                 ))
    //                 .await;
    //             return;
    //         }
    //     };
    //     let name = claims.sub; //username from jwt
    //
    //     // add user to the room
    //     let is_new_user = {
    //         let mut rooms = state.rooms.lock().await;
    //         if let Some(room) = rooms.get_mut(&room_id) {
    //             room.online_users.insert(name.clone())
    //         } else {
    //             false
    //         }
    //     };
    //     // Send history
    //     {
    //         let rooms = state.rooms.lock().await;
    //         if let Some(room) = rooms.get(&room_id) {
    //             for msg in &room.messages {
    //                 if sender
    //                     .send(Message::Text(msg.clone().into()))
    //                     .await
    //                     .is_err()
    //                 {
    //                     return;
    //                 }
    //             }
    //         }
    //     }
    //     // ========================
    //     // First wait for the join message
    //     // ========================
    //     if is_new_user {
    //         let system_msg = ServerMessage::System {
    //             content: format!("{} joined the room", name),
    //         };
    //         if let Ok(json) = serde_json::to_string(&system_msg) {
    //             let _ = tx.send(json.clone());
    //             save_message(&state, &room_id, &json).await;
    //         }
    //     };
    //
    //     broadcast_online_users(&state, &room_id, &tx).await;
    //     Some(name)
    // };

    let mut send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            if sender.send(Message::Text(msg.into())).await.is_err() {
                break;
            }
        }
    });
    // ===========================
    // Task 2: Receive message from client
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
            // client disconnected -> remove from online list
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
            };

            if let Ok(json) = serde_json::to_string(&system_msg) {
                let _ = tx.send(json.clone());
                save_message(&state, &room_id, &json).await;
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
