//! AI assistant chat endpoint (NVIDIA NIM) for the Woody Mini App.
//!
//! POST /api/chat  { message, init_data? } -> { reply } | typed error
//!
//! The API key is read from the environment at runtime (NVIDIA_API_KEY) and
//! is NEVER logged, returned, or compiled in. If the key is absent the
//! endpoint answers 503 with an honest message — no fake reply is ever made.

use axum::{extract::State, http::StatusCode, routing::post, Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::AppState;

const NIM_CHAT_URL: &str = "https://integrate.api.nvidia.com/v1/chat/completions";
const NIM_MODEL: &str = "nvidia/nemotron-3.5-bolt-e4b";
const MAX_MESSAGE_LEN: usize = 2000;
const MAX_TOKENS: u32 = 200;

pub(crate) fn routes() -> Router<AppState> {
    Router::new().route("/chat", post(chat_post))
}

#[derive(Debug, Deserialize)]
pub struct ChatRequest {
    message: String,
    #[serde(default)]
    init_data: String,
}

#[derive(Debug, Serialize)]
pub struct ChatResponse {
    reply: String,
}

fn error_body(msg: &str) -> Json<Value> {
    Json(json!({ "error": msg }))
}

/// Ask NVIDIA NIM for a short Woody-community assistant reply.
/// Returns Err(StatusCode) on any failure; never fabricates an answer.
async fn nim_reply(message: &str) -> Result<String, StatusCode> {
    let key = std::env::var("NVIDIA_API_KEY").unwrap_or_default();
    if key.trim().is_empty() {
        tracing::warn!("chat: NVIDIA_API_KEY not configured");
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }

    let system = "Ты — краткий вежливый ассистент Woody Phangan Community (Пхукет). \
        Помогаешь с EVENTS (мероприятия), QUESTS (квесты), GARDEN (сад), \
        гостевой карточкой и реферальной программой. Отвечай 1-3 предложениями \
        на языке вопроса (RU/EN). Не выдумывай конкретные цены, даты и объекты — \
        предлагай уточнить детали или написать в Telegram. Будь дружелюбным.";

    let body = json!({
        "model": NIM_MODEL,
        "messages": [
            { "role": "system", "content": system },
            { "role": "user", "content": message }
        ],
        "max_tokens": MAX_TOKENS,
        "temperature": 0.4,
        "stream": false
    });

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(25))
        .build()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let resp = client
        .post(NIM_CHAT_URL)
        .header("Authorization", format!("Bearer {}", key))
        .header("content-type", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|e| {
            tracing::error!("chat: NIM request failed: {}", e);
            StatusCode::BAD_GATEWAY
        })?;

    if !resp.status().is_success() {
        tracing::error!("chat: NIM returned HTTP {}", resp.status());
        return Err(StatusCode::BAD_GATEWAY);
    }

    let value: Value = resp.json().await.map_err(|_| StatusCode::BAD_GATEWAY)?;
    let reply = value["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("")
        .trim()
        .to_string();

    if reply.is_empty() {
        tracing::warn!("chat: NIM returned empty reply");
        return Err(StatusCode::BAD_GATEWAY);
    }
    Ok(reply)
}

async fn chat_post(
    State(_state): State<AppState>,
    Json(req): Json<ChatRequest>,
) -> Result<Json<ChatResponse>, (StatusCode, Json<Value>)> {
    let message = req.message.trim();
    if message.is_empty() {
        return Err((StatusCode::BAD_REQUEST, error_body("empty message")));
    }
    if message.len() > MAX_MESSAGE_LEN {
        return Err((StatusCode::BAD_REQUEST, error_body("message too long")));
    }
    // `init_data` is accepted for wire compatibility with chat_plugin.t27 but
    // not required: the assistant is public and never exposes user data.
    let _ = req.init_data;

    match nim_reply(message).await {
        Ok(reply) => Ok(Json(ChatResponse { reply })),
        Err(code) => Err((code, error_body("assistant unavailable"))),
    }
}
