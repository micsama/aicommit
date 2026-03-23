use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<Message>,
    pub temperature: f32,
    pub stream: bool,
}

#[derive(Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
}

#[derive(Deserialize)]
pub struct ChatResponseChunk {
    #[serde(default)]
    pub choices: Vec<ChoiceChunk>,
}

#[derive(Deserialize)]
pub struct ChoiceChunk {
    pub delta: Delta,
    #[serde(default)]
    pub finish_reason: Option<String>,
}

#[derive(Deserialize, Default)]
pub struct Delta {
    pub role: Option<String>,
    pub content: Option<String>,
}

#[derive(Copy, Clone, Debug)]
pub enum CommitMode {
    Commit,
    Amend,
}

#[derive(Copy, Clone, Debug)]
pub enum DiffBase {
    Staged,
    Parent,
    Root,
}

pub struct DiffPayload {
    pub diff: String,
    pub stat: String,
}
