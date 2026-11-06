use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use axum_extra::extract::CookieJar;
use bcrypt::{DEFAULT_COST, hash};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{auth::verify_jwt, state::AppState};

#[derive(Deserialize)]
pub struct CreateRoomRequest {
    pub name: String,
    pub password: Option<String>,
}

#[derive(Serialize)]
pub struct RoomResponse {
    pub id: String,
    pub name: String,
    pub invite_code: String,
    pub has_password: bool,
}

#[derive(Deserialize)]
pub struct JoinRoomRequest {
    pub room_id: Option<String>,
    pub invite_code: Option<String>,
    pub password: Option<String>,
}

fn generate_invite_code() -> String {
    let num = rand::random_range(0..1_000_000);
    format!("{:06}", num)
}

pub async fn create_room(
    State(state): State<Arc<AppState>>,
    jar: CookieJar,
    Json(payload): Json<CreateRoomRequest>,
) -> Result<Json<RoomResponse>, StatusCode> {
    let token = jar
        .get("token")
        .map(|c| c.value().to_string())
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let claims = verify_jwt(&token, &state.jwt_secret).map_err(|_| StatusCode::UNAUTHORIZED)?;

    let user_id = claims.user_id;

    let name = payload.name.trim().to_string();

    if name.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    let room_id = Uuid::now_v7().to_string();
    let invite_code = generate_invite_code();

    let password_hash = match payload.password {
        Some(pw) if !pw.trim().is_empty() => {
            Some(hash(pw.trim(), DEFAULT_COST).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?)
        }
        _ => None,
    };

    sqlx::query(
        r#"
        INSERT INTO rooms (id, name, created_by, password_hash, invite_code)
        VALUES(?,?,?,?,?)
        "#,
    )
    .bind(&room_id)
    .bind(&name)
    .bind(user_id)
    .bind(&password_hash)
    .bind(&invite_code)
    .execute(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Creator automatically become member
    sqlx::query("INSERT INTO room_members (room_id, user_id) VALUES (?, ?)")
        .bind(&room_id)
        .bind(user_id)
        .execute(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(RoomResponse {
        id: room_id,
        name,
        invite_code,
        has_password: password_hash.is_some(),
    }))
}

pub async fn join_room(
    State(state): State<Arc<AppState>>,
    jar: CookieJar,
    Json(payload): Json<JoinRoomRequest>,
) -> Result<Json<RoomResponse>, StatusCode> {
    let token = jar
        .get("token")
        .map(|c| c.value().to_string())
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let claims = verify_jwt(&token, &state.jwt_secret).map_err(|_| StatusCode::UNAUTHORIZED)?;

    let user_id = claims.user_id;

    let room = if let Some(code) = &payload.invite_code {
        sqlx::query_as::<_, (String, String, Option<String>, String)>(
            "SELECT id, name, password_hash, invite_code FROM rooms WHERE invite_code = ?",
        )
        .bind(code.trim())
        .fetch_optional(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    } else if let Some(room_id) = &payload.room_id {
        sqlx::query_as::<_, (String, String, Option<String>, String)>(
            "SELECT id, name, password_hash, invite_code FROM rooms WHERE id = ?",
        )
        .bind(room_id)
        .fetch_optional(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    } else {
        return Err(StatusCode::BAD_REQUEST);
    };

    let Some((id, name, password_hash, invite_code)) = room else {
        return Err(StatusCode::NOT_FOUND);
    };

    // if room has password, verify it
    if let Some(hash_value) = password_hash {
        let pw = payload.password.unwrap_or_default();
        let valid = bcrypt::verify(pw.trim(), &hash_value).unwrap_or(false);
        if !valid {
            return Err(StatusCode::UNAUTHORIZED);
        }
    }

    // Add membership (ignore if already member)
    let _ = sqlx::query("INSERT OR IGNORE INTO room_members (room_id, user_id) VALUES (?,?)")
        .bind(&id)
        .bind(user_id)
        .execute(&state.db)
        .await;
    Ok(Json(RoomResponse {
        id,
        name,
        invite_code,
        has_password: true,
    }))
}

#[derive(Serialize)]
pub struct MyRoomItem {
    pub id: String,
    pub name: String,
    pub invite_code: String,
    pub has_password: bool,
    pub is_owner: bool,
}

pub async fn my_rooms(
    State(state): State<Arc<AppState>>,
    jar: CookieJar,
) -> Result<Json<Vec<MyRoomItem>>, StatusCode> {
    let token = jar
        .get("token")
        .map(|c| c.value().to_string())
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let claims = verify_jwt(&token, &state.jwt_secret).map_err(|_| StatusCode::UNAUTHORIZED)?;
    let user_id = claims.user_id;

    let rows = sqlx::query_as::<_, (String, String, String, Option<String>, i64)>(
        r#"
        SELECT
            r.id,
            r.name,
            r.invite_code,
            r.password_hash,
            r.created_by
        FROM rooms r
        INNER JOIN room_members m ON m.room_id = r.id
        WHERE m.user_id = ?
        ORDER BY r.created_at DESC
        "#,
    )
    .bind(user_id)
    .fetch_all(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let rooms = rows
        .into_iter()
        .map(
            |(id, name, invite_code, password_hash, created_by)| MyRoomItem {
                id,
                name,
                invite_code,
                has_password: password_hash.is_some(),
                is_owner: created_by == user_id,
            },
        )
        .collect();
    Ok(Json(rooms))
}

#[derive(Serialize)]
pub struct RoomDetail {
    pub id: String,
    pub name: String,
    pub invite_code: String,
    pub has_password: bool,
}

pub async fn get_room(
    Path(room_id): Path<String>,
    State(state): State<Arc<AppState>>,
    jar: CookieJar,
) -> Result<Json<RoomDetail>, StatusCode> {
    let token = jar
        .get("token")
        .map(|c| c.value().to_string())
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let claims = verify_jwt(&token, &state.jwt_secret).map_err(|_| StatusCode::UNAUTHORIZED)?;

    // must be a member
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
        return Err(StatusCode::FORBIDDEN);
    }

    let row = sqlx::query_as::<_, (String, String, String, Option<String>)>(
        "SELECT id, name,invite_code, password_hash FROM rooms WHERE id = ?",
    )
    .bind(&room_id)
    .fetch_optional(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let Some((id, name, invite_code, password_hash)) = row else {
        return Err(StatusCode::NOT_FOUND);
    };

    Ok(Json(RoomDetail {
        id,
        name,
        invite_code,
        has_password: password_hash.is_some(),
    }))
}
