use sqlx::{SqlitePool, sqlite::SqlitePoolOptions};

pub async fn create_pool() -> SqlitePool {
    SqlitePoolOptions::new()
        .max_connections(5)
        .connect("sqlite:chat.db?mode=rwc")
        .await
        .expect("Failed to connect to Sqlite")
}

pub async fn init_db(pool: &SqlitePool) {
    // users table
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            username TEXT NOT NULL UNIQUE,
            password_hash TEXT NOT NULL,
            created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        )
        "#,
    )
    .execute(pool)
    .await
    .expect("Failed to create users table");

    // message table
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS messages (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            room_id TEXT NOT NULL,
            message_json TEXT NOT NULL,
            created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        )
        "#,
    )
    .execute(pool)
    .await
    .expect("Failed to creat messages table");

    // Index for faster room queries
    sqlx::query(
        r#"
        CREATE INDEX IF NOT EXISTS idx_messages_room_id
        ON messages (room_id)
        "#,
    )
    .execute(pool)
    .await
    .expect("Failed to create index");
}
