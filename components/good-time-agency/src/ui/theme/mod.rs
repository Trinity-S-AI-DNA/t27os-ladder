//! Dual theme CSS variables — Dark (default) and Light opt-in pixel-art.
//!
//! Themes are applied via `data-theme="light"` / `data-theme="dark"` on the
//! `<html>` element. Components read CSS variables so a single component works
//! in both themes.

use crate::trios::core::Lang;
use crate::trios::i18n::t;
use crate::ui::lang::{current_lang, set_app_lang};
use crate::ui::routes::Route;
use crate::ui::state::use_theme_state;
use dioxus::prelude::*;

pub const CSS_VARS: &str = r#"
:root {
    /* Dark theme (default) — matches styles/variables.css dark block. */
    --bg-primary: #0a0a0f;
    --bg-secondary: #0a0a0f;
    --bg-tertiary: #0a0a0f;
    --border: #222222;
    --text-primary: #ffffff;
    --text-secondary: #888888;
    --green: #39ff14;
    --cyan: #00e5ff;
    --yellow: #ffe600;
    --purple: #b388ff;
    --red: #ff4757;
    --pixel-shadow: 4px 4px 0 #000;
    --pixel-border: 2px solid var(--border);
    --input-bg: #0a0a0f;
    --input-text: #ffffff;
    --muted-bg: #0a0a0f;
    --muted-text: #888888;
    --card-bg: #0a0a0f;
    --shadow: 4px 4px 0 #000;
}

/* Light theme is opt-in: the boot script sets data-theme="light" when the
   user explicitly toggled it or Telegram/OS reports light. */
html[data-theme="light"] {
    --bg-primary: #ffffff;
    --bg-secondary: #f8fafc;
    --bg-tertiary: #f1f5f9;
    --border: #e2e8f0;
    --text-primary: #0f172a;
    --text-secondary: #64748b;
    --green: #39ff14;
    --cyan: #06b6d4;
    --yellow: #f59e0b;
    --purple: #8b5cf6;
    --red: #ef4444;
    --pixel-shadow: 2px 2px 0 #000;
    --pixel-border: 2px solid var(--border);
    --input-bg: #f8fafc;
    --input-text: #0f172a;
    --muted-bg: #f1f5f9;
    --muted-text: #64748b;
    --card-bg: #ffffff;
    --shadow: 0 4px 12px rgba(0, 0, 0, 0.06);
}

/* Pixel art fonts */
@font-face {
    font-family: 'Inter';
    src: url('/assets/fonts/PressStart2P.woff2') format('woff2');
    font-display: swap;
}

/* Button styles */
.btn {
    font-family: 'Inter', monospace;
    border: var(--pixel-border);
    padding: 8px 16px;
    font-size: 11px;
    text-transform: uppercase;
    cursor: pointer;
    box-shadow: var(--pixel-shadow);
}

.btn-primary {
    background: var(--green);
    color: #000;
}

.btn-secondary {
    background: var(--cyan);
    color: #000;
}

.btn-outline {
    background: transparent;
    color: var(--green);
}

/* Card styles */
.card {
    background: var(--card-bg);
    border: var(--pixel-border);
    box-shadow: var(--pixel-shadow);
    padding: 16px;
}

/* Navigation */
.bottom-nav {
    position: fixed;
    bottom: 0;
    left: 0;
    right: 0;
    background: var(--bg-secondary);
    border-top: var(--pixel-border);
    display: flex;
    justify-content: space-around;
    padding: 8px 0;
}

/* Modal */
.modal-backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.5);
    display: flex;
    align-items: center;
    justify-content: center;
}

.modal {
    background: var(--card-bg);
    border: var(--pixel-border);
    box-shadow: var(--pixel-shadow);
    max-width: 90vw;
}
"#;

pub fn inject_theme() -> String {
    format!("<style>{}</style>", CSS_VARS)
}

/// Theme enum. Dark is the default; light is an explicit choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Theme {
    Light,
    #[default]
    Dark,
}

impl Theme {
    pub fn as_str(&self) -> &'static str {
        match self {
            Theme::Light => "light",
            Theme::Dark => "dark",
        }
    }

    pub fn toggle(&mut self) {
        *self = match *self {
            Theme::Light => Theme::Dark,
            Theme::Dark => Theme::Light,
        };
    }
}

/// Icon-only theme switch for the screen header.
/// Light mode shows the moon (go dark). Dark mode shows the sun (go light).
#[component]
pub fn ThemeMark() -> Element {
    let mut theme = use_theme_state();
    let dark = matches!(*theme.read(), Theme::Dark);
    let label = if dark {
        t(current_lang(), "theme.light")
    } else {
        t(current_lang(), "theme.dark")
    };

    rsx! {
        button {
            class: "theme-mark",
            aria_label: "{label}",
            title: "{label}",
            onclick: move |_| {
                // Mark the choice explicit: from now on the boot script in
                // index.html treats the saved theme as authoritative and
                // stops auto-following Telegram colorScheme / OS preference.
                #[cfg(target_arch = "wasm32")]
                if let Some(window) = web_sys::window() {
                    if let Ok(Some(storage)) = window.local_storage() {
                        let _ = storage.set_item("wwb_theme_explicit", "1");
                    }
                }
                theme.write().toggle();
            },
            if dark {
                svg {
                    view_box: "0 0 24 24", width: "18", height: "18",
                    fill: "none", stroke: "currentColor", stroke_width: "1.6",
                    stroke_linecap: "round",
                    circle { cx: "12", cy: "12", r: "4" }
                    path { d: "M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4" }
                }
            } else {
                svg {
                    view_box: "0 0 24 24", width: "18", height: "18",
                    fill: "none", stroke: "currentColor", stroke_width: "1.6",
                    stroke_linecap: "round", stroke_linejoin: "round",
                    path { d: "M21 14.5A8.5 8.5 0 1 1 9.5 3 7 7 0 0 0 21 14.5z" }
                }
            }
        }
    }
}

/// Language toggle button for the header — RU / EN.
#[component]
pub fn LangToggle() -> Element {
    let lang = current_lang();
    let label = if lang == Lang::Russian { "EN" } else { "RU" };
    let target = if lang == Lang::Russian {
        Lang::English
    } else {
        Lang::Russian
    };

    rsx! {
        button {
            class: "lang-toggle",
            aria_label: "{label}",
            title: "{label}",
            onclick: move |_| {
                crate::ui::lang::set_app_lang(target);
            },
            "{label}"
        }
    }
}

/// Shared top bar: monogram, wordmark, and the theme switch.
/// An empty title hides the large page heading.
#[component]
pub fn BrandBar(
    #[props(default)] title: String,
    #[props(default)] subtitle: String,
    #[props(default)] back_label: String,
) -> Element {
    let nav = navigator();
    let nav_back = nav;
    rsx! {
        div {
            class: "brand-head",
            header {
                class: "brand-bar",
                button {
                    class: "brand-lockup",
                    aria_label: "Good Time Agency",
                    onclick: move |_| { nav.push(Route::Home {}); },
                    img {
                        src: "{crate::ui::assets::logo::MAIN}",
                        alt: "Good Time Agency",
                        style: "height:28px; width:auto; border-radius:6px; display:block;",
                    }
                    span {
                        class: "brand-words",
                        span { class: "brand-name", "Good Time" }
                        span { class: "brand-place", "Agency" }
                    }
                }
                div {
                    class: "brand-actions",
                    ThemeMark {}
                    LangToggle {}
                }
            }
            if !back_label.is_empty() {
                button {
                    class: "brand-back",
                    onclick: move |_| { nav_back.push(Route::Catalog {}); },
                    "{back_label}"
                }
            }
            if !title.is_empty() {
                div {
                    class: "screen-title",
                    h1 { "{title}" }
                    if !subtitle.is_empty() {
                        p { "{subtitle}" }
                    }
                }
            }
        }
    }
}
