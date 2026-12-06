//! GIVEL PHUKET — профиль клиента с реферальной программой.

use crate::trios::core::Lang;
use crate::trios::i18n::t;
use crate::ui::api::context::api_base_url;
use crate::ui::api::local_client::LocalClient;
use crate::ui::components::bottom_nav::BottomNav;
use crate::ui::lang::current_lang;
use crate::ui::routes::Route;
use crate::ui::theme::BrandBar;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use dioxus::prelude::*;
use qrcode::QrCode;
use serde::Deserialize;
use web_sys;

#[derive(Debug, Clone, Deserialize)]
pub struct GivelProfile {
    pub total_spent: Option<f64>,
    pub bonus_balance: Option<f64>,
    pub referral_code: Option<String>,
    pub referral_count: Option<i32>,
    pub invited_count: Option<i32>,
    pub orders_count: Option<i32>,
    pub tier: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GivelProfileResponse {
    pub profile: Option<GivelProfile>,
}

#[derive(Clone, Copy, PartialEq)]
enum GivelTier {
    Starter,
    Bronze,
    Silver,
    Gold,
}

impl GivelTier {
    fn all() -> [Self; 4] {
        [Self::Starter, Self::Bronze, Self::Silver, Self::Gold]
    }

    fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Self::Starter, Lang::Russian) => "Новичок",
            (Self::Starter, _) => "Starter",
            (Self::Bronze, Lang::Russian) => "Бронза",
            (Self::Bronze, _) => "Bronze",
            (Self::Silver, Lang::Russian) => "Серебро",
            (Self::Silver, _) => "Silver",
            (Self::Gold, Lang::Russian) => "Золото",
            (Self::Gold, _) => "Gold",
        }
    }

    fn color(self) -> &'static str {
        match self {
            Self::Starter => "#8b8b9e",
            Self::Bronze => "#b388ff",
            Self::Silver => "#00e5ff",
            Self::Gold => "#ffe600",
        }
    }

    fn cashback(self) -> u8 {
        match self {
            Self::Starter => 0,
            Self::Bronze => 3,
            Self::Silver => 5,
            Self::Gold => 7,
        }
    }

    fn threshold(self) -> f64 {
        match self {
            Self::Starter => 0.0,
            Self::Bronze => 50_000.0,
            Self::Silver => 200_000.0,
            Self::Gold => 500_000.0,
        }
    }

    fn emoji(self) -> &'static str {
        match self {
            Self::Starter => "🌱",
            Self::Bronze => "🥉",
            Self::Silver => "🥈",
            Self::Gold => "🥇",
        }
    }

    fn css_class(self) -> &'static str {
        match self {
            Self::Starter => "tier-card tier-starter",
            Self::Bronze => "tier-card tier-bronze",
            Self::Silver => "tier-card tier-silver",
            Self::Gold => "tier-card tier-gold",
        }
    }
}

fn format_thb(v: f64) -> String {
    let rounded = v as i64;
    let mut s = rounded.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.insert(0, ' ');
        }
        out.insert(0, c);
    }
    out + " THB"
}

#[component]
fn StatCard(value: String, label: &'static str, color: &'static str) -> Element {
    let _ = color;
    rsx! {
        div {
            class: "stat-card",
            div { class: "stat-value", "{value}" }
            div { class: "stat-label", "{label}" }
        }
    }
}

#[component]
fn TierCard(tier: GivelTier, lang: Lang, is_current: bool, is_unlocked: bool) -> Element {
    let label = tier.label(lang);
    let cashback = tier.cashback();
    let threshold = tier.threshold() as i64;
    let class = if is_current {
        "tier-card on"
    } else {
        "tier-card"
    };
    let fade = if is_unlocked { "" } else { "opacity:0.45;" };

    rsx! {
        div {
            class: "{class}",
            style: "{fade}",
            div { class: "tier-name", "{label}" }
            div { class: "tier-meta", "{cashback}% кэшбэк" }
            if !is_unlocked {
                div { class: "tier-meta", "от {threshold} THB" }
            }
        }
    }
}

#[component]
pub fn ProfileScreen() -> Element {
    let lang = current_lang();
    let _nav = navigator();

    let mut profile = use_signal(|| Option::<GivelProfile>::None);
    let mut loading = use_signal(|| true);
    let mut error = use_signal(|| Option::<String>::None);

    use_effect(move || {
        let mut profile = profile.clone();
        let mut loading = loading.clone();
        spawn(async move {
            let url = format!("{}/api/givel/profile?telegram_id=0", api_base_url());
            match LocalClient::new().get(&url).send().await {
                Ok(resp) if resp.status().is_success() => {
                    if let Ok(text) = resp.text().await {
                        if let Ok(data) = serde_json::from_str::<GivelProfileResponse>(&text) {
                            profile.set(data.profile);
                        }
                    }
                    loading.set(false);
                }
                _ => {
                    // Fallback mock profile when backend is unavailable
                    let mock = GivelProfile {
                        total_spent: Some(125_000.0),
                        bonus_balance: Some(3_500.0),
                        referral_code: Some("DEMO123".to_string()),
                        referral_count: Some(4),
                        invited_count: Some(2),
                        orders_count: Some(12),
                        tier: Some("Silver".to_string()),
                    };
                    profile.set(Some(mock));
                    loading.set(false);
                }
            }
        });
    });

    let profile_opt = profile.read().clone();
    let is_loading = *loading.read();

    let referral_code = profile_opt
        .as_ref()
        .and_then(|p| p.referral_code.clone())
        .unwrap_or_else(|| "0".to_string());

    let invited_count = profile_opt
        .as_ref()
        .and_then(|p| p.invited_count)
        .unwrap_or(0);

    let orders_count = profile_opt
        .as_ref()
        .and_then(|p| p.orders_count)
        .unwrap_or(0);

    let total_spent = profile_opt
        .as_ref()
        .and_then(|p| p.total_spent)
        .filter(|v| v.is_finite())
        .unwrap_or(0.0)
        .max(0.0);

    let bonus_balance = profile_opt
        .as_ref()
        .and_then(|p| p.bonus_balance)
        .filter(|v| v.is_finite())
        .unwrap_or(0.0)
        .max(0.0);

    let current_tier = if total_spent >= GivelTier::Gold.threshold() {
        GivelTier::Gold
    } else if total_spent >= GivelTier::Silver.threshold() {
        GivelTier::Silver
    } else if total_spent >= GivelTier::Bronze.threshold() {
        GivelTier::Bronze
    } else {
        GivelTier::Starter
    };

    let next_tier = match current_tier {
        GivelTier::Starter => GivelTier::Bronze,
        GivelTier::Bronze => GivelTier::Silver,
        GivelTier::Silver => GivelTier::Gold,
        GivelTier::Gold => GivelTier::Gold,
    };

    let next_threshold = next_tier.threshold();
    let progress_pct = if next_threshold > 0.0 {
        ((total_spent / next_threshold) * 100.0).min(100.0) as i32
    } else {
        100
    };
    let remaining = (next_threshold - total_spent).max(0.0);
    let total_spent_str = format_thb(total_spent);
    let bonus_str = format!("B{}", bonus_balance as i32);
    let remaining_str = format_thb(remaining);

    let bot_user = "givel_phuket_bot";
    let ref_link = format!("https://t.me/{bot_user}?start=ref{referral_code}");
    let ref_link_for_qr = ref_link.clone();
    let qr_data_uri = QrCode::new(ref_link_for_qr.as_bytes())
        .ok()
        .map(|code| {
            let svg_str = code
                .render::<qrcode::render::svg::Color>()
                .min_dimensions(280, 280)
                .dark_color(qrcode::render::svg::Color("#0f172a"))
                .light_color(qrcode::render::svg::Color("#ffffff"))
                .quiet_zone(true)
                .build();
            format!(
                "data:image/svg+xml;base64,{}",
                STANDARD.encode(svg_str.as_bytes())
            )
        })
        .unwrap_or_default();

    let ref_link_copy1 = ref_link.clone();
    let ref_link_copy2 = ref_link.clone();

    rsx! {
        div {
            class: "app-container givel-page",

            BrandBar { title: "Профиль", subtitle: "Личный кабинет и реферальная программа" }

            if is_loading {
                div {
                    style: "display:flex;justify-content:center;padding:60px 20px;color:#64748b;font-size:16px;",
                    "Загрузка профиля…"
                }
            } else if let Some(ref err) = error.read().clone() {
                div {
                    style: "padding:0 16px 16px;text-align:center;",
                    div {
                        style: "background:#fef2f2;border:3px solid #ef4444;border-radius:12px;padding:16px;color:#ef4444;font-size:14px;font-weight:700;box-shadow:0 4px 12px rgba(239,68,68,0.15);",
                        "{err}"
                    }
                    button {
                        class: "givel-btn",
                        style: "margin-top:12px;",
                        onclick: move |_| {
                            if let Some(w) = web_sys::window() {
                                let _ = w.location().reload();
                            }
                        },
                        "Повторить"
                    }
                }
            } else {
                div {
                    class: "tier-grid",
                    for tier in GivelTier::all() {
                        TierCard {
                            tier,
                            lang,
                            is_current: tier == current_tier,
                            is_unlocked: total_spent >= tier.threshold(),
                        }
                    }
                }

                div {
                    class: "plain-card",
                    style: "text-align:center;",
                    div { style: "font-size:17px;font-weight:600;color:var(--text);letter-spacing:-0.02em;", "Givel Phuket" }
                    div { style: "font-size:12px;color:var(--text2);margin-top:4px;", "Клиентская карта" }
                }

                div {
                    class: "plain-card",
                    style: "text-align:center;",
                    img {
                        src: "{qr_data_uri}",
                        style: "width:240px;height:240px;display:block;margin:0 auto;background:#fff;border-radius:16px;padding:12px;box-shadow:0 8px 24px rgba(15,23,42,0.12);border:1px solid #e2e8f0;",
                        alt: "QR-код реферальной ссылки"
                    }
                    div {
                        style: "font-size:14px;font-weight:600;color:var(--text);margin-top:14px;",
                        "Реферальная ссылка"
                    }
                    div {
                        style: "font-size:12px;color:var(--text2);margin:8px 0 14px;word-break:break-all;",
                        "{ref_link}"
                    }
                        div {
                            style: "display:flex;gap:10px;",
                            button {
                                class: "givel-btn-quiet",
                                style: "flex:1;width:auto;",
                                onclick: move |_| {
                                    let text = ref_link_copy1.clone();
                                    if let Some(w) = web_sys::window() {
                                        let cb = w.navigator().clipboard();
                                        let _ = cb.write_text(&text);
                                    }
                                },
                                "Копировать"
                            }
                            button {
                                class: "givel-btn",
                                style: "flex:1;width:auto;",
                                onclick: move |_| {
                                    let text = format!("Присоединяйтесь ко мне в GIVEL PHUKET! Моя реферальная ссылка: {}", ref_link_copy2.clone());
                                    if let Some(w) = web_sys::window() {
                                        let cb = w.navigator().clipboard();
                                        let _ = cb.write_text(&text);
                                    }
                                },
                                "Поделиться"
                            }
                        }
                        div {
                            style: "font-size:14px;color:#64748b;margin-top:16px;font-weight:700;",
                            "Приглашено друзей: {invited_count}"
                        }
                }

                div {
                    style: "padding:0 16px 16px;",
                    div {
                        class: "stat-grid",
                        StatCard { value: total_spent_str.clone(), label: "Потрачено", color: "#3e4650" }
                        StatCard { value: bonus_str.clone(), label: "Бонусный баланс", color: "#ffe600" }
                        StatCard { value: orders_count.to_string(), label: "Заказов", color: "#00e5ff" }
                        StatCard { value: invited_count.to_string(), label: "Приглашено", color: "#b388ff" }
                    }
                }

                if current_tier != GivelTier::Gold {
                    div {
                        style: "padding:0 16px 24px;",
                        div {
                            style: "font-size:12px;color:#64748b;margin-bottom:6px;font-weight:700;",
                            "До следующего уровня: {next_tier.label(lang)}"
                        }
                        div {
                            style: "background:var(--bg2);border:1px solid var(--border);height:6px;overflow:hidden;",
                            div {
                                style: "background:linear-gradient(90deg,#8b939e,#2a3138);height:100%;width:{progress_pct}%;",
                            }
                        }
                        div {
                            style: "display:flex;justify-content:space-between;font-size:12px;color:#64748b;margin-top:4px;font-weight:600;",
                            span { "{total_spent_str} / {format_thb(next_threshold)}" }
                            span { "осталось: {remaining_str}" }
                        }
                    }
                }

                BottomNav {}
            }
        }
    }
}
