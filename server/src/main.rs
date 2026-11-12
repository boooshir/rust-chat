mod auth;
mod db;
mod handlers;
mod message;
mod state;
mod utils;

use std::{collections::HashMap, env, sync::Arc};

use axum::{
    Router,
    extract::{Path, State, WebSocketUpgrade},
    http::{self, HeaderValue, Method, StatusCode},
    response::IntoResponse,
    routing::{get, post},
};
use axum_extra::extract::CookieJar;
use tokio::sync::Mutex;
use tower_http::cors::CorsLayer;

use crate::{
    auth::verify_jwt,
    db::{create_pool, init_db},
    handlers::{
        auth::{login, logout, me, register},
        rooms::{create_room, get_room, join_room, my_rooms},
        ws::handle_socket,
    },
    state::AppState,
};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();

    // initialize database
    let pool = create_pool().await;
    init_db(&pool).await;

    let host = env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let port = env::var("PORT").unwrap_or_else(|_| "3001".to_string());
    let addr = format!("{}:{}", host, port);

    let jwt_secret = env::var("JWT_SECRET").expect("JWT_SECRET must be set");
    let state = Arc::new(AppState {
        rooms: Mutex::new(HashMap::new()),
        jwt_secret,
        db: pool,
    });

    let frontent_origin =
        env::var("FRONTEND_ORIGIN").unwrap_or_else(|_| "http://localhost:3000".to_string());

    let cors = CorsLayer::new()
        .allow_origin(frontent_origin.parse::<HeaderValue>().unwrap())
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers([http::header::CONTENT_TYPE, http::header::AUTHORIZATION])
        .allow_credentials(true);

    let app = Router::new()
        .route("/", get(|| async { "Chat backend is running" }))
        .route("/api/register", post(register))
        .route("/api/login", post(login))
        .route("/api/logout", post(logout))
        .route("/api/me", get(me))
        .route("/api/rooms/{room_id}", get(get_room))
        .route("/api/rooms/my", get(my_rooms))
        .route("/api/rooms", post(create_room))
        .route("/api/rooms/join", post(join_room))
        .route("/ws/{room_id}", get(ws_handler))
        .layer(cors)
        .with_state(state);

    // === FIXED BIND ===
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("Failed to bind to 0.0.0.0:3001");

    println!("🚀 Server running on http://{}", addr);
    println!("🔌 WebSocket endpoint: ws://{}/ws", addr);

    axum::serve(listener, app).await.unwrap();
}

async fn ws_handler(
    Path(room_id): Path<String>,
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
    jar: CookieJar,
) -> impl IntoResponse {
    let token = match jar.get("token") {
        Some(cookie) => cookie.value().to_string(),
        None => {
            return (StatusCode::UNAUTHORIZED, "Missing token").into_response();
        }
    };

    //verify JWT
    let claims = match verify_jwt(&token, &state.jwt_secret) {
        Ok(claims) => claims,
        Err(_) => {
            return (StatusCode::UNAUTHORIZED, "Invalid token").into_response();
        }
    };

    let username = claims.username;
    let user_id = claims.user_id;

    let is_member = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM room_members WHERE room_id = ? AND user_id = ?",
    )
    .bind(&room_id)
    .bind(claims.user_id)
    .fetch_one(&state.db)
    .await
    .unwrap_or(0)
        > 0;
    if !is_member {
        return (StatusCode::FORBIDDEN, "Not a member of this room").into_response();
    }
    ws.on_upgrade(move |socket| handle_socket(socket, state, room_id, user_id, username))
}
