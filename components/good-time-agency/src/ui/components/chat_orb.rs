//! Woody Assistant ORB — floating avatar (bottom-right) opening a glass chat
//! overlay. ORDER WOODY_CHAT_ORB_V1. Ported from tri-claw-concierge's proven
//! orb pattern; branding and transport adapted to Woody.
//!
//! TRANSPORT: prototype-first. No live assistant endpoint exists in Woody, so
//! messages are stored locally and tagged "prototype". No reply is fabricated;
//! the http backend in chat_transport.rs returns an honest nack until a real
//! endpoint is added. A Telegram fallback link is provided for real help.

use crate::trios::core::Lang;
// Brand logo (pixel Woody with the W badge) — not the "ava.webp" stoner art.
use crate::ui::assets::logo::MAIN as BRAND_LOGO;
use crate::ui::lang::current_lang;
use dioxus::prelude::*;

use crate::ui::components::chat_orb_spec::{DRAFT_KEY, HISTORY_KEY, PROTOTYPE_NOTICE};
use crate::ui::components::chat_transport::{self, Backend};

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
struct ChatMsg {
    from_user: bool,
    text: String,
    #[serde(default)]
    prototype: bool,
    #[serde(default)]
    is_ai: bool,
}

/// Global chat state: survives navigation (single instance, no remount loss).
static CHAT_OPEN: GlobalSignal<bool> = Signal::global(|| false);
static MESSAGES: GlobalSignal<Vec<ChatMsg>> = Signal::global(Vec::new);
static DRAFT: GlobalSignal<String> = Signal::global(String::new);

fn load_persisted() {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window() {
            if let Ok(Some(storage)) = window.local_storage() {
                if let Ok(Some(d)) = storage.get_item(DRAFT_KEY) {
                    *DRAFT.write() = d;
                }
                if let Ok(Some(h)) = storage.get_item(HISTORY_KEY) {
                    let msgs: Vec<ChatMsg> = serde_json::from_str(&h).unwrap_or_default();
                    *MESSAGES.write() = msgs;
                }
            }
        }
    }
}

fn persist() {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window() {
            if let Ok(Some(storage)) = window.local_storage() {
                let _ = storage.set_item(DRAFT_KEY, &DRAFT.read().clone());
                let _ = storage.set_item(
                    HISTORY_KEY,
                    &serde_json::to_string(&*MESSAGES.read()).unwrap_or_default(),
                );
            }
        }
    }
}

/// ORB + overlay. Mount globally alongside BottomNav.
#[component]
pub fn ChatOrb() -> Element {
    let lang = current_lang();
    let mut initialized = use_signal(|| false);

    use_effect(move || {
        if !*initialized.read() {
            initialized.set(true);
            load_persisted();
        }
    });

    let open = move || {
        if MESSAGES.read().is_empty() {
            MESSAGES.write().push(ChatMsg {
                from_user: false,
                text: if lang == Lang::Russian {
                    "Привет! Это ассистент Woody. Задай вопрос — пока ответы сохраняются локально, а реальную помощь можно получить в Telegram.".to_string()
                } else {
                    "Hi! This is the Woody assistant. Ask away — replies are stored locally for now; real help is available in Telegram.".to_string()
                },
                prototype: true,
                is_ai: false,
            });
            persist();
        }
        *CHAT_OPEN.write() = true;
    };

    let mut input = use_signal(|| String::new());
    let mut sending = use_signal(|| false);
    let mut error_msg = use_signal(String::new);

    let mut send = move || {
        let text = input.read().trim().to_string();
        if text.is_empty() || *sending.read() {
            return;
        }
        sending.set(true);
        error_msg.set(String::new());
        // Store the user message locally first (prototype history is honest).
        MESSAGES.write().push(ChatMsg {
            from_user: true,
            text: text.clone(),
            prototype: true,
            is_ai: false,
        });
        input.set(String::new());
        *DRAFT.write() = String::new();
        persist();

        let lang2 = lang;
        let cfg = crate::ui::components::chat_config::load_config();
        let backend = Backend::from_config(&cfg.transport.plugin);
        spawn(async move {
            let reply: Option<String> = match backend {
                Backend::Http => {
                    // Real assistant: POST to our own /api/chat (NVIDIA NIM).
                    let url = format!("{}/api/chat", crate::ui::api::context::api_base_url());
                    let body = serde_json::json!({ "message": text }).to_string();
                    match crate::ui::api::http::post_json(&url, &body).await {
                        Ok(raw) => serde_json::from_str::<serde_json::Value>(&raw)
                            .ok()
                            .and_then(|v| v["reply"].as_str().map(|s| s.to_string())),
                        Err(_) => None,
                    }
                }
                Backend::Prototype => None,
                Backend::Unconfigured => None,
            };
            sending.set(false);
            if let Some(answer) = reply {
                MESSAGES.write().push(ChatMsg {
                    from_user: false,
                    text: answer,
                    prototype: false,
                    is_ai: true,
                });
                persist();
            } else {
                // Honest failure: no fabricated reply.
                error_msg.set(if lang2 == Lang::Russian {
                    "Ассистент сейчас недоступен. Попробуйте ещё раз или напишите в Telegram.".to_string()
                } else {
                    "Assistant is unavailable. Try again or message us on Telegram.".to_string()
                });
            }
        });
    };

    let mut attach_note = move || {
        // Attachments are disabled in prototype mode; show an honest note
        // rather than pretending a file was uploaded.
        error_msg.set(if lang == Lang::Russian {
            "Вложения пока недоступны в прототипе.".to_string()
        } else {
            "Attachments are not available in prototype mode.".to_string()
        });
    };

    rsx! {
        if *CHAT_OPEN.read() {
            div { class: "chat-panel",
                div { class: "chat-head",
                    img { class: "chat-head-ava", src: "{BRAND_LOGO}", alt: "assistant" }
                    div { class: "chat-head-name",
                        {if lang == Lang::Russian { "Ассистент Woody".to_string() } else { "Woody Assistant".to_string() }}
                    }
                    button {
                        class: "chat-close",
                        aria_label: "close",
                        onclick: move |_| *CHAT_OPEN.write() = false,
                        "✕"
                    }
                }
                div { class: "chat-body",
                    for (i, m) in MESSAGES.read().iter().enumerate() {
                        div {
                            key: "{i}",
                            class: if m.from_user { "chat-msg chat-me" } else { "chat-msg" },
                            if m.is_ai {
                                span { class: "chat-ai-tag", "AI" }
                            }
                            span { class: "chat-text", "{m.text}" }
                            if m.prototype {
                                span { class: "chat-proto-tag", "prototype" }
                            }
                        }
                    }
                    if *sending.read() {
                        // Thinking indicator — shown while NIM is generating.
                        div { class: "chat-msg chat-thinking",
                            div { class: "chat-thinking-dots",
                                span { class: "chat-dot" }
                                span { class: "chat-dot" }
                                span { class: "chat-dot" }
                            }
                            span { class: "chat-proto-tag",
                                {if lang == Lang::Russian { "ассистент думает…" } else { "assistant is thinking…" }}
                            }
                        }
                    }
                }
                if !error_msg.read().is_empty() {
                    div { class: "chat-msg", style: "color: var(--text2); font-size: 12px; padding: 0 12px;",
                        "{error_msg}"
                    }
                }
                div { class: "chat-input-row",
                    button { class: "chat-attach", onclick: move |_| attach_note(), "📎" }
                    input {
                        class: "chat-input",
                        placeholder: if lang == Lang::Russian { "Сообщение…" } else { "Message…" },
                        value: "{DRAFT}",
                        oninput: move |e| {
                            let v = e.value().clone();
                            *DRAFT.write() = v.clone();
                            input.set(v);
                        },
                        onkeydown: move |e: KeyboardEvent| {
                            if e.key() == Key::Enter {
                                send();
                            }
                        },
                    }
                    button { class: "chat-send", onclick: move |_| send(), "➤" }
                }
                div { class: "chat-tg-fallback",
                    button {
                        class: "chat-tg-link",
                        onclick: move |_| crate::ui::share::open_telegram_link(
                            &format!("https://t.me/{}", crate::ui::share::BOT_USERNAME)
                        ),
                        {if lang == Lang::Russian { "Написать в Telegram" } else { "Chat in Telegram" }}
                    }
                }
            }
        } else {
            button {
                class: "chat-orb",
                aria_label: if lang == Lang::Russian { "Ассистент Woody" } else { "Woody assistant" },
                onclick: move |_| open(),
                img { class: "chat-orb-ava", src: "{BRAND_LOGO}", alt: "assistant" }
                span { class: "chat-orb-dot" }
            }
        }
    }
}
