use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Serialize)]
pub struct OllamaOptions {
    pub num_ctx: u32,
    pub num_predict: i32,
}

#[derive(Serialize)]
pub struct OllamaChatRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    pub stream: bool,
    pub format: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub think: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_alive: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<OllamaOptions>,
}

#[derive(Deserialize)]
pub struct OllamaChatResponse {
    pub model: String,
    pub message: ChatMessage,
    pub done_reason: String,
    pub total_duration: u64,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct FinancialReport {
    pub total_duration: u64,
    pub done_reason: String,
    pub report: String,
}
