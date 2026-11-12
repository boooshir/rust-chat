use std::sync::Arc;

use crate::{auth::create_jwt, state::AppState};
use axum::{
    Json,
    extract::State,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use axum_extra::extract::{CookieJar, cookie::Cookie};
use bcrypt::{DEFAULT_COST, hash, verify};
use cookie::SameSite;
use serde::{Deserialize, Serialize};
use time::Duration as TimeDuration;

#[derive(Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct AuthResponse {
    pub username: String,
    pub message: String,
}

fn create_auth_cookie(token: &str, is_prod: bool) -> Cookie<'static> {
    let mut cookie = Cookie::build(("token", token.to_string()))
        .http_only(true)
        .secure(false)
        .same_site(SameSite::Lax)
        .path("/")
        .max_age(TimeDuration::hours(24));

    if is_prod {
        cookie = cookie.secure(true).same_site(SameSite::None);
    } else {
        cookie = cookie.secure(false).same_site(SameSite::Lax);
    }
    cookie.into()
}

pub async fn register(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<RegisterRequest>,
) -> Result<Json<AuthResponse>, StatusCode> {
    let username = payload.username.trim().to_string();
    let password = payload.password.trim().to_string();
    if username.is_empty() || password.len() < 4 {
        return Err(StatusCode::BAD_REQUEST);
    }

    let password_hash =
        hash(password, DEFAULT_COST).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let result = sqlx::query("INSERT INTO users (username, password_hash) VALUES (?,?)")
        .bind(&username)
        .bind(&password_hash)
        .execute(&state.db)
        .await;
    match result {
        Ok(_) => {
            // let token = create_jwt(&username, &state.jwt_secret)
            //     .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

            let response = Json(AuthResponse {
                username: username.clone(),
                message: "Registered successfully".to_string(),
            });

            Ok(response)
        }
        Err(_) => Err(StatusCode::CONFLICT), // username already exists
    }
}

pub async fn login(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<LoginRequest>,
) -> Result<Response, StatusCode> {
    let username = payload.username.trim().to_string();
    let password = payload.password.trim().to_string();

    let row = sqlx::query_as::<_, (i64, String)>(
        "SELECT id, password_hash from users WHERE username = ?",
    )
    .bind(&username)
    .fetch_optional(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let Some((user_id, password_hash)) = row else {
        return Err(StatusCode::UNAUTHORIZED);
    };

    let valid = verify(password, &password_hash).unwrap_or(false);

    if !valid {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let token = create_jwt(user_id, &username, &state.jwt_secret)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let is_prod = std::env::var("RUST_ENV")
        .map(|v| v == "production")
        .unwrap_or(false);
    println!("is production : {}", is_prod);
    let cookie = create_auth_cookie(&token, true);

    let mut response = Json(AuthResponse {
        username: username.clone(),
        message: "Login successful".to_string(),
    })
    .into_response();

    response
        .headers_mut()
        .insert(header::SET_COOKIE, cookie.to_string().parse().unwrap());
    Ok(response)
}

pub async fn logout(jar: CookieJar) -> impl IntoResponse {
    let cookie = Cookie::build(("token", ""))
        .http_only(true)
        .path("/")
        .max_age(TimeDuration::seconds(0))
        .build();

    (jar.remove(cookie), StatusCode::OK)
}

pub async fn me(
    State(state): State<Arc<AppState>>,
    jar: CookieJar,
) -> Result<Json<AuthResponse>, StatusCode> {
    let token = jar
        .get("token")
        .map(|c| c.value().to_string())
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let claims =
        crate::auth::verify_jwt(&token, &state.jwt_secret).map_err(|_| StatusCode::UNAUTHORIZED)?;

    Ok(Json(AuthResponse {
        username: claims.username,
        message: "Authenticated".to_string(),
    }))
}
