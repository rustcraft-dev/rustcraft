use bevy::prelude::Resource;
use serde::{Deserialize, Serialize};

use super::LangText;

/// Longest chat message the server accepts, in characters, and the most the chat field takes:
/// a paragraph. At 4 bytes a character at most, the history the server keeps
/// (`CHAT_MAX_HISTORY` messages) stays well within a message of its channel.
pub const CHAT_MAX_MESSAGE_LENGTH: usize = 1024;

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone)]
pub struct ChatMessageRequest {
    pub content: String,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone)]
pub struct FullChatMessage {
    pub content: String,
    pub author: String,
    pub timestamp: u64,
}

/// A link at the end of an answer of the server (`ServerToClientMessage::LinkedChat`): its words,
/// a text of the language files, and the command a click on it runs, as if its reader typed it.
#[derive(Serialize, Deserialize, PartialEq, Debug, Clone)]
pub struct ChatLink {
    pub label: LangText,
    pub command: String,
}

#[derive(Resource, Default, Serialize, Deserialize, PartialEq, Debug, Clone)]
pub struct ChatConversation {
    pub messages: Vec<FullChatMessage>,
}
