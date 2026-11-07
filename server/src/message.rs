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

    #[serde(rename = "edit_message")]
    EditMessage { id: String, content: String },

    #[serde(rename = "delete_message")]
    DeleteMessage { id: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ServerMessage {
    #[serde(rename = "chat")]
    Chat {
        id: String,
        username: String,
        content: String,
        timestamp: String,
        edited: bool,
    },

    #[serde(rename = "system")]
    System { content: String, timestamp: String },

    #[serde(rename = "online_users")]
    OnlineUsers { users: Vec<String> },

    #[serde(rename = "typing")]
    Typing { username: String },

    #[serde(rename = "message_updated")]
    MessageUpdated {
        id: String,
        content: String,
        timestamp: String,
    },

    #[serde(rename = "message_deleted")]
    MessageDeleted { id: String },

    #[serde(rename = "error")]
    Error { content: String },
}
