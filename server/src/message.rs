use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ClientMessage {
    #[serde(rename = "chat")]
    Chat { content: String },

    #[serde(rename = "join")]
    Join { token: String },

    #[serde(rename = "typing")]
    Typing {},
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ServerMessage {
    #[serde(rename = "chat")]
    Chat { username: String, content: String },

    #[serde(rename = "system")]
    System { content: String },

    #[serde(rename = "online_users")]
    OnlineUsers { users: Vec<String> },

    #[serde(rename = "typing")]
    Typing { username: String },

    #[serde(rename = "error")]
    Error { content: String },
}
