use std::{
    collections::HashSet,
    sync::Arc,
    time::{Duration, Instant},
};

use axum::{
    Router,
    extract::{
        State, WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    response::IntoResponse,
    routing::get,
};
use futures_util::{SinkExt, StreamExt, lock::Mutex};
use serde::{Deserialize, Serialize};
use tokio::{sync::broadcast, time::interval};
use tower_http::cors::{Any, CorsLayer};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
enum ClientMessage {
    #[serde(rename = "chat")]
    Chat { username: String, content: String },
    #[serde(rename = "join")]
    Join { username: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
enum ServerMessage {
    #[serde(rename = "chat")]
    Chat { username: String, content: String },

    #[serde(rename = "system")]
    System { content: String },

    #[serde(rename = "online_users")]
    OnlineUsers { users: Vec<String> },
}

struct AppState {
    tx: broadcast::Sender<String>,
    online_users: Mutex<HashSet<String>>,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let (tx, _rx) = broadcast::channel(100);
    let state = Arc::new(AppState {
        tx,
        online_users: Mutex::new(HashSet::new()),
    });

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/", get(|| async { "Chat backend is running" }))
        .route("/ws", get(ws_handler))
        .layer(cors)
        .with_state(state);

    // === FIXED BIND ===
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3001")
        .await
        .expect("Failed to bind to 0.0.0.0:3001");

    println!("🚀 Server running on http://0.0.0.0:3001");
    println!("🔌 WebSocket endpoint: ws://0.0.0.0:3001/ws");

    axum::serve(listener, app).await.unwrap();
}

async fn ws_handler(ws: WebSocketUpgrade, State(state): State<Arc<AppState>>) -> impl IntoResponse {
    ws.on_upgrade(|socket| handle_socket(socket, state))
}

async fn broadcast_online_users(state: &AppState) {
    let users = {
        let guard = state.online_users.lock().await;
        let mut list: Vec<String> = guard.iter().cloned().collect();
        list.sort();
        list
    };
    let msg = ServerMessage::OnlineUsers { users };
    if let Ok(json) = serde_json::to_string(&msg) {
        let _ = state.tx.send(json);
    }
}

async fn handle_socket(socket: WebSocket, state: Arc<AppState>) {
    let (mut sender, mut receiver) = socket.split();

    let mut rx = state.tx.subscribe();

    let mut username: Option<String> = None;

    // ========================
    // Task 1: Send message + Heartbeat
    // ========================

    let mut send_task = tokio::spawn(async move {
        let mut heartbeat = interval(Duration::from_secs(15));
        let last_pong = Instant::now();

        loop {
            tokio::select! {
                result = rx.recv() => {
                    match result {
                        Ok(msg) => {
                            if sender.send(Message::Text(msg.into())).await.is_err(){
                                break;
                            }
                        }
                        Err(_) => break,
                    }
                }

                // Heartbeat tick
                _ = heartbeat.tick() => {
                        if last_pong.elapsed() > Duration::from_secs(45) {
                            print!("Client timed out (no pong)");
                            break;
                        }

                        // Send ping
                        if sender.send(Message::Ping(vec![1,2,3].into())).await.is_err() {
                            break;
                        }
                    }
            }
        }
    });
    // ===========================
    // Task 2: Receive message from client
    // ===========================

    let mut recv_task = tokio::spawn({
        let tx = state.tx.clone();
        async move {
            while let Some(Ok(msg)) = receiver.next().await {
                match msg {
                    Message::Text(text) => {
                        if let Ok(client_msg) = serde_json::from_str::<ClientMessage>(&text) {
                            match client_msg {
                                ClientMessage::Join { username: name } => {
                                    // add user to online list
                                    {
                                        let mut users = state.online_users.lock().await;
                                        users.insert(name.clone());
                                    }
                                    username = Some(name.clone());
                                    // Announce join
                                    let system_msg = ServerMessage::System {
                                        content: format!("{} joined the chat", name),
                                    };
                                    if let Ok(json) = serde_json::to_string(&system_msg) {
                                        let _ = tx.send(json);
                                    };
                                    // broadcast updated online list
                                    broadcast_online_users(&state).await;
                                }
                                ClientMessage::Chat {
                                    username: name,
                                    content,
                                } => {
                                    let chat_msg = ServerMessage::Chat {
                                        username: name,
                                        content,
                                    };

                                    if let Ok(json) = serde_json::to_string(&chat_msg) {
                                        let _ = tx.send(json);
                                    }
                                }
                            }
                        }
                    }
                    Message::Pong(_) => {
                        // Client replied to our ping → connection is alive
                        // (We handle the "last_pong" in the other task via a channel if needed.
                        // For simplicity we just keep the connection open here)
                    }
                    Message::Close(_) => break,
                    _ => {}
                }
            }
            // client disconnected -> remove from online list
            if let Some(name) = username {
                {
                    let mut users = state.online_users.lock().await;
                    users.remove(&name);
                }
                let system_msg = ServerMessage::System {
                    content: format!("{} left the chat", name),
                };

                if let Ok(json) = serde_json::to_string(&system_msg) {
                    let _ = tx.send(json);
                }

                // broadcast updated online list
                broadcast_online_users(&state).await;
            }
        }
    });

    tokio::select! {
        _ = &mut send_task => recv_task.abort(),
        _ = &mut recv_task => send_task.abort(),
    }
}
