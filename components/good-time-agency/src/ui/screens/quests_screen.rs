// Quests screen — Good Time Agency island quests catalogue.
//
// Quests live in their own domain (`/api/quests`): quad-bike routes,
// secret-beach walks and treasure hunts with duration, conditions and an
// optional price. Booking creates a `quest_booking` in one step.

use crate::ui::api::context::api_base_url;
use crate::ui::api::http::{fetch_text_full, post_json_authed_idempotent_full};
use crate::ui::components::bottom_nav::BottomNav;
use crate::ui::components::skeleton::{Skeleton, SkeletonShape};
use crate::ui::telegram::{use_telegram_id, use_telegram_init_data};
use dioxus::prelude::*;
use serde_json::Value;

/// One quest card row: (id, title, description, duration_minutes,
/// difficulty, price_baht, conditions, image_url).
type QuestRow = (
    String,
    String,
    String,
    i64,
    String,
    f64,
    Option<String>,
    Option<String>,
);

fn quest_from_value(v: &Value) -> Option<QuestRow> {
    let id = v.get("id").and_then(|s| s.as_str())?.to_string();
    let title = v
        .get("title")
        .and_then(|s| s.as_str())
        .unwrap_or("Квест")
        .to_string();
    let description = v
        .get("description")
        .and_then(|s| s.as_str())
        .unwrap_or("")
        .to_string();
    let duration_min = v
        .get("duration_minutes")
        .and_then(|d| d.as_i64())
        .unwrap_or(120);
    let difficulty = v
        .get("difficulty")
        .and_then(|s| s.as_str())
        .unwrap_or("easy")
        .to_string();
    let price_baht = v
        .get("price_baht")
        .and_then(|p| p.as_f64())
        .filter(|p| p.is_finite())
        .unwrap_or(0.0);
    let conditions = v
        .get("conditions")
        .and_then(|s| s.as_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    let image_url = v
        .get("image_url")
        .and_then(|s| s.as_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    Some((
        id,
        title,
        description,
        duration_min,
        difficulty,
        price_baht,
        conditions,
        image_url,
    ))
}

fn difficulty_label(difficulty: &str) -> &'static str {
    match difficulty {
        "medium" => "средний",
        "hard" => "сложный",
        _ => "лёгкий",
    }
}

#[component]
pub fn QuestsScreen() -> Element {
    let telegram_id = use_telegram_id();
    let init_data = use_telegram_init_data();
    let mut quests: Signal<Vec<QuestRow>> = use_signal(Vec::new);
    let mut loading = use_signal(|| true);
    let mut error = use_signal(|| None::<String>);
    // Booking feedback per quest id: None = idle, Some(true) = booked,
    // Some(false) = failed.
    let mut booked: Signal<std::collections::HashMap<String, bool>> =
        use_signal(std::collections::HashMap::new);

    use_effect(move || {
        spawn(async move {
            let url = format!("{}/api/quests", api_base_url());
            match fetch_text_full(&url).await {
                Ok((status, body)) if (200..300).contains(&status) => {
                    let parsed: Value = serde_json::from_str(&body).unwrap_or_default();
                    let rows: Vec<QuestRow> = parsed
                        .get("quests")
                        .and_then(|q| q.as_array())
                        .map(|arr| arr.iter().filter_map(quest_from_value).collect())
                        .unwrap_or_default();
                    quests.set(rows);
                    loading.set(false);
                    error.set(None);
                }
                Ok((status, _)) => {
                    loading.set(false);
                    error.set(Some(format!("Не удалось загрузить квесты ({status})")));
                }
                Err(e) => {
                    loading.set(false);
                    error.set(Some(e));
                }
            }
        });
    });

    let list = quests.read().clone();
    let has_error = error.read().is_some();
    let is_loading = *loading.read();

    rsx! {
        div { class: "screen quests-screen",
            style: "padding: 16px 16px 96px 16px; max-width: 640px; margin: 0 auto;",
            div { style: "margin-bottom: 16px;",
                h1 { style: "font-size: 24px; font-weight: 800; margin: 0 0 4px 0;",
                    "🧭 Квесты по острову"
                }
                p { style: "color: #8a8f98; margin: 0; font-size: 14px;",
                    "Квадроциклы, секретные пляжи и поиски сокровищ — приключения от Good Time Agency."
                }
            }
            if is_loading {
                Skeleton { shape: SkeletonShape::Rectangle, width: Some("100%".into()), height: Some("120".into()) }
                Skeleton { shape: SkeletonShape::Rectangle, width: Some("100%".into()), height: Some("120".into()) }
            } else if has_error {
                div { style: "color: #ff4757; font-size: 14px; padding: 24px 0;",
                    "{error.read().clone().unwrap_or_default()}"
                }
            } else if list.is_empty() {
                div { style: "color: #8a8f98; font-size: 14px; padding: 24px 0;",
                    "Пока нет активных квестов — скоро появятся новые маршруты."
                }
            } else {
                div { style: "display: flex; flex-direction: column; gap: 14px;",
                    for (id, title, description, duration_min, difficulty, price_baht, conditions, image_url) in list.into_iter() {
                        div { key: "{id}",
                            style: "background: #16181d; border: 1px solid #262a33; border-radius: 16px; overflow: hidden;",
                            if let Some(url) = image_url {
                                img { src: "{url}", style: "width: 100%; height: 150px; object-fit: cover; display: block;" }
                            }
                            div { style: "padding: 14px 16px;",
                                div { style: "display: flex; align-items: center; justify-content: space-between; margin-bottom: 6px; gap: 8px;",
                                    h2 { style: "font-size: 17px; font-weight: 700; margin: 0; flex: 1;", "{title}" }
                                    span {
                                        style: "background: #262a33; border-radius: 10px; padding: 2px 8px; font-size: 12px; color: #8a8f98; white-space: nowrap;",
                                        "⛰ {difficulty_label(&difficulty)}"
                                    }
                                }
                                p { style: "color: #a8adb5; font-size: 13px; margin: 0 0 6px 0;", "{description}" }
                                div { style: "display: flex; flex-wrap: wrap; gap: 10px; font-size: 12px; color: #8a8f98; margin-bottom: 6px;",
                                    span { "⏱ {duration_min} мин" }
                                    if price_baht > 0.0 {
                                        span { "💰 {price_baht} ฿" }
                                    } else {
                                        span { "💰 бесплатно" }
                                    }
                                }
                                if let Some(cond) = conditions {
                                    p { style: "color: #6b7078; font-size: 12px; margin: 0 0 10px 0;", "📋 {cond}" }
                                }
                                {
                                    let already = booked.read().get(&id).copied();
                                    let tid = telegram_id;
                                    let id_snapshot = id.clone();
                                    let init_snapshot = init_data.clone();
                                    rsx! {
                                        button {
                                            class: "btn btn-primary",
                                            style: "width: 100%; padding: 10px 0; border-radius: 12px; font-size: 14px; font-weight: 700; border: none; cursor: pointer;",
                                            disabled: tid.is_none() || already.is_some(),
                                            onclick: move |_| {
                                                if tid.is_none() || already.is_some() { return; }
                                                let url = format!("{}/api/quests/{}/book", api_base_url(), urlencoding::encode(&id_snapshot));
                                                let idem = format!("quest_{}_{}_{}", id_snapshot, tid.unwrap_or(0), js_sys::Date::now() as u64);
                                                let body = serde_json::json!({ "telegram_id": tid.unwrap_or(0), "seats": 1 }).to_string();
                                                let init = init_snapshot.clone();
                                                let id_for_state = id_snapshot.clone();
                                                spawn(async move {
                                                    let ok = match post_json_authed_idempotent_full(&url, &init, &idem, &body).await {
                                                        Ok((status, _)) if (200..300).contains(&status) => true,
                                                        _ => false,
                                                    };
                                                    booked.write().insert(id_for_state, ok);
                                                });
                                            },
                                            match already {
                                                Some(true) => "✅ Вы записаны",
                                                Some(false) => "⚠️ Не удалось — повторите",
                                                None if tid.is_none() => "Откройте через Telegram",
                                                None => "Забронировать",
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        BottomNav { cart_count: 0 }
    }
}
