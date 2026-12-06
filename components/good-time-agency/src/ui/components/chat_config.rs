//! Compile-time mirror of specs/t27os/chat_config.toml (WASM cannot read the
//! filesystem). The TOML is the source of truth; keep these values in sync.
//! Woody default is prototype: no live assistant endpoint exists yet.

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct ChatConfig {
    pub transport: Transport,
    pub features: Features,
    pub ui: Ui,
    pub storage: Storage,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Transport {
    pub plugin: String,
    pub endpoint: String,
    pub api_key: String,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Features {
    pub prototype_mode: bool,
    pub allow_attachments: bool,
    pub enable_ai_tag: bool,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Ui {
    pub orb_size: u32,
    pub avatar_size: u32,
    pub panel_bg: String,
    pub panel_blur: String,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Storage {
    pub chat_open_key: String,
    pub draft_key: String,
    pub history_key: String,
}

/// Mirror of specs/t27os/chat_config.toml — prototype by default.
pub fn load_config() -> ChatConfig {
    ChatConfig {
        transport: Transport {
            plugin: "http".into(),
            endpoint: String::new(),
            api_key: String::new(),
        },
        features: Features {
            prototype_mode: true,
            allow_attachments: false,
            enable_ai_tag: false,
        },
        ui: Ui {
            orb_size: 88,
            avatar_size: 88,
            panel_bg: "rgba(18,18,20,0.72)".into(),
            panel_blur: "blur(24px)".into(),
        },
        storage: Storage {
            chat_open_key: "chat_open".into(),
            draft_key: "chat_draft".into(),
            history_key: "chat_history".into(),
        },
    }
}
