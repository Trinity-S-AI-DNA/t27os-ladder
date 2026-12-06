//! Admin tab for Good Time Agency island quests («Квесты по острову»):
//! full CRUD, seat capacity and per-quest booking management.

use super::admin_screen::{admin_token, ImageUpload};
use crate::ui::api::context::api_base_url;
use crate::ui::api::local_client::LocalClient;
use crate::ui::telegram::{use_telegram_id, use_telegram_init_data};
use dioxus::prelude::*;
use serde::Deserialize;

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
struct AdminAgencyQuest {
    #[serde(default)]
    id: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    title_en: Option<String>,
    #[serde(default)]
    description: String,
    #[serde(default)]
    description_en: Option<String>,
    #[serde(default)]
    duration_minutes: i64,
    #[serde(default)]
    difficulty: String,
    #[serde(default)]
    price_baht: Option<f64>,
    #[serde(default)]
    image_url: Option<String>,
    #[serde(default)]
    conditions: Option<String>,
    #[serde(default)]
    conditions_en: Option<String>,
    #[serde(default)]
    meeting_point: Option<String>,
    #[serde(default)]
    max_seats: Option<i64>,
    #[serde(default)]
    is_active: bool,
}

#[derive(Deserialize)]
struct AdminQuestList {
    #[serde(default)]
    quests: Vec<AdminAgencyQuest>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
struct AdminQuestBooking {
    #[serde(default)]
    id: String,
    #[serde(default)]
    telegram_id: i64,
    #[serde(default)]
    seats: i64,
    #[serde(default)]
    status: String,
    #[serde(default)]
    username: Option<String>,
    #[serde(default)]
    first_name: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct QuestDraft {
    id: Option<String>,
    title: String,
    title_en: String,
    description: String,
    description_en: String,
    duration_minutes: String,
    difficulty: String,
    price_baht: String,
    image_url: String,
    conditions: String,
    conditions_en: String,
    meeting_point: String,
    max_seats: String,
    is_active: bool,
}

fn admin_telegram_id() -> i64 {
    if let Some(id) = use_telegram_id() {
        return id;
    }
    #[cfg(target_arch = "wasm32")]
    {
        return web_sys::window()
            .and_then(|w| w.local_storage().ok())
            .flatten()
            .and_then(|s| s.get_item("wwb_admin_telegram_id").ok())
            .flatten()
            .and_then(|value| value.parse().ok())
            .unwrap_or(0);
    }
    #[cfg(not(target_arch = "wasm32"))]
    0
}

async fn call_admin(
    method: &str,
    path: &str,
    body: Option<serde_json::Value>,
    init_data: String,
    telegram_id: i64,
) -> Result<String, String> {
    let client = LocalClient::new();
    let url = format!("{}/api{}", api_base_url(), path);
    let request = match method {
        "POST" => client.post(&url),
        "PUT" => client.put(&url),
        "DELETE" => client.delete(&url),
        _ => client.get(&url),
    }
    .header("X-Telegram-Init-Data", init_data)
    .header("X-Admin-Token", admin_token())
    .header("X-Admin-Telegram-Id", telegram_id.to_string());
    let request = if let Some(body) = body {
        request.json(&body)
    } else {
        request
    };
    let response = request.send().await.map_err(|e| format!("Сеть: {e}"))?;
    let status = response.status().as_u16();
    let text = response.text().await.unwrap_or_default();
    if (200..300).contains(&status) {
        Ok(text)
    } else {
        Err(format!(
            "HTTP {status}: {}",
            text.chars().take(180).collect::<String>()
        ))
    }
}

const INPUT: &str = "box-sizing:border-box;width:100%;background:#10101a;color:#f2f2f5;border:1px solid #3b3b50;border-radius:8px;padding:11px 12px;font-size:14px;margin-top:6px;";
const LABEL: &str = "display:block;color:var(--text-secondary);font-size:12px;margin-top:12px;";
const BUTTON: &str = "border:0;border-radius:8px;padding:10px 13px;font-weight:800;cursor:pointer;";

fn difficulty_label(difficulty: &str) -> &'static str {
    match difficulty {
        "medium" => "средний",
        "hard" => "сложный",
        _ => "лёгкий",
    }
}

#[component]
pub(crate) fn QuestsAdmin() -> Element {
    let init_data = use_telegram_init_data();
    let telegram_id = admin_telegram_id();
    let mut quests = use_signal(Vec::<AdminAgencyQuest>::new);
    let mut booking_rows = use_signal(Vec::<AdminQuestBooking>::new);
    let mut booking_quest_title = use_signal(String::new);
    let mut booking_quest_id = use_signal(String::new);
    let mut loading = use_signal(|| true);
    let mut error = use_signal(String::new);
    let mut notice = use_signal(String::new);
    let mut reload = use_signal(|| 0u32);
    let mut quest_draft = use_signal(|| None::<QuestDraft>);

    let init_for_load = init_data.clone();
    let _ = use_resource(move || {
        let init = init_for_load.clone();
        let _ = *reload.read();
        async move {
            loading.set(true);
            match call_admin("GET", "/admin/quests", None, init, telegram_id).await {
                Ok(body) => match serde_json::from_str::<AdminQuestList>(&body) {
                    Ok(value) => {
                        quests.set(value.quests);
                        error.set(String::new());
                    }
                    Err(_) => error.set("Сервер вернул непонятный список квестов".into()),
                },
                Err(message) => error.set(message),
            }
            loading.set(false);
        }
    });

    let init_for_save = init_data.clone();
    rsx! {
        div {
            div { class: "admin-card-meta", "Островные квесты Good Time Agency: квадроциклы, секретные пляжи, поиски сокровищ. Здесь задаются описание, длительность, сложность, цена, место сбора и лимит мест; записи участников видны по кнопке «Записи»." }
            if !notice.read().is_empty() { div { class: "admin-badge success", style: "margin:10px 0;", "{notice}" } }
            if !error.read().is_empty() { div { class: "admin-badge danger", style: "margin:10px 0;", "{error}" } }
            button { class: "admin-btn primary", onclick: move |_| quest_draft.set(Some(QuestDraft { duration_minutes: "120".into(), difficulty: "easy".into(), is_active: true, ..Default::default() })), "+ Новый квест" }

            if *loading.read() {
                div { class: "admin-empty", "Загрузка…" }
            } else if quests.read().is_empty() {
                div { class: "admin-empty", "Квестов пока нет. Создайте первый маршрут по острову." }
            } else {
                div { style: "display:flex;flex-direction:column;gap:14px;margin-top:14px;",
                    for quest in quests.read().clone() {
                        {
                            let edit = quest.clone();
                            let delete_id = quest.id.clone();
                            let bookings_id = quest.id.clone();
                            let bookings_title = quest.title.clone();
                            let init_bookings_quest = init_data.clone();
                            let init_delete_quest = init_data.clone();
                            let seats_note = quest.max_seats.map(|m| format!(" · Лимит мест: {m}")).unwrap_or_default();
                            let price_note = quest
                                .price_baht
                                .map(|p| format!(" · {p:.0} ฿"))
                                .unwrap_or_else(|| " · бесплатно".into());
                            rsx! { div { key: "quest-{quest.id}", class: "admin-card", style: "margin:0;",
                                div { style: "display:flex;gap:12px;align-items:flex-start;",
                                    if let Some(img) = quest.image_url.clone() {
                                        if !img.is_empty() { img { src: "{img}", alt: "", style: "width:92px;height:72px;object-fit:cover;border-radius:8px;" } }
                                    }
                                    div { style: "flex:1;min-width:0;",
                                        div { class: "admin-card-title", style: "margin:0;", "{quest.title}" }
                                        div { class: if quest.is_active { "admin-badge success" } else { "admin-badge" }, if quest.is_active { "Активен" } else { "Скрыт" } }
                                        div { class: "admin-card-meta", "⏱ {quest.duration_minutes} мин · {difficulty_label(&quest.difficulty)}{price_note}{seats_note}" }
                                        if let Some(mp) = quest.meeting_point.clone() {
                                            if !mp.is_empty() { div { class: "admin-card-meta", "📍 {mp}" } }
                                        }
                                    }
                                }
                                if !quest.description.is_empty() { p { style: "white-space:pre-wrap;font-size:13px;line-height:1.45;", "{quest.description}" } }
                                div { style: "display:flex;gap:7px;flex-wrap:wrap;margin-top:10px;",
                                    button { class: "admin-btn secondary admin-btn-sm", onclick: move |_| quest_draft.set(Some(QuestDraft {
                                        id: Some(edit.id.clone()),
                                        title: edit.title.clone(),
                                        title_en: edit.title_en.clone().unwrap_or_default(),
                                        description: edit.description.clone(),
                                        description_en: edit.description_en.clone().unwrap_or_default(),
                                        duration_minutes: edit.duration_minutes.to_string(),
                                        difficulty: edit.difficulty.clone(),
                                        price_baht: edit.price_baht.map(|p| format!("{p:.2}")).unwrap_or_default(),
                                        image_url: edit.image_url.clone().unwrap_or_default(),
                                        conditions: edit.conditions.clone().unwrap_or_default(),
                                        conditions_en: edit.conditions_en.clone().unwrap_or_default(),
                                        meeting_point: edit.meeting_point.clone().unwrap_or_default(),
                                        max_seats: edit.max_seats.map(|m| m.to_string()).unwrap_or_default(),
                                        is_active: edit.is_active,
                                    })), "✏️ Редактировать" }
                                    button { class: "admin-btn secondary admin-btn-sm", onclick: move |_| {
                                        let init = init_bookings_quest.clone();
                                        let qid = bookings_id.clone();
                                        let qtitle = bookings_title.clone();
                                        booking_quest_title.set(qtitle);
                                        booking_quest_id.set(qid.clone());
                                        spawn(async move {
                                            match call_admin("GET", &format!("/admin/quests/{qid}/bookings"), None, init, telegram_id).await {
                                                Ok(body) => match serde_json::from_str::<serde_json::Value>(&body) {
                                                    Ok(value) => {
                                                        let list: Vec<AdminQuestBooking> = value
                                                            .get("bookings")
                                                            .and_then(|v| v.as_array())
                                                            .map(|arr| arr.iter().filter_map(|b| serde_json::from_value(b.clone()).ok()).collect())
                                                            .unwrap_or_default();
                                                        booking_rows.set(list);
                                                        error.set(String::new());
                                                    }
                                                    Err(_) => error.set("Не удалось разобрать записи".into()),
                                                },
                                                Err(message) => error.set(message),
                                            }
                                        });
                                    }, "📋 Записи" }
                                    button { class: "admin-btn danger admin-btn-sm", onclick: move |_| {
                                        let init = init_delete_quest.clone();
                                        let delete_id2 = delete_id.clone();
                                        spawn(async move {
                                            match call_admin("DELETE", &format!("/admin/quests/{delete_id2}"), None, init, telegram_id).await {
                                                Ok(_) => { notice.set("Квест удалён".into()); let next = { *reload.read() + 1 }; reload.set(next); }
                                                Err(message) => error.set(message),
                                            }
                                        });
                                    }, "Удалить" }
                                }
                            } }
                        }
                    }
                }
            }

            if !booking_rows.read().is_empty() {
                div { class: "admin-card", style: "margin-top:16px;",
                    div { class: "admin-modal-title", "Записи: {booking_quest_title}" }
                    for b in booking_rows.read().clone() {
                        {
                            let cancel_booking = b.clone();
                            let init_cancel = init_data.clone();
                            let who = match (&b.username, &b.first_name) {
                                (Some(u), _) if !u.is_empty() => format!("@{u}"),
                                (_, Some(f)) if !f.is_empty() => f.clone(),
                                _ => format!("id {}", b.telegram_id),
                            };
                            let status_color = match b.status.as_str() {
                                "confirmed" => "#39ff14",
                                "pending_confirmation" => "#ffe600",
                                _ => "#64748b",
                            };
                            rsx! { div { key: "qb-{b.id}", style: "display:flex;gap:10px;align-items:center;background:#12121d;border:1px solid #303044;border-radius:8px;padding:9px;margin-top:8px;",
                                div { style: "flex:1;min-width:0;",
                                    div { style: "font-weight:800;font-size:13px;", "{who}" }
                                    div { style: "font-size:11px;color:{status_color};", "{b.status} · мест: {b.seats}" }
                                }
                                if b.status == "confirmed" || b.status == "pending_confirmation" {
                                    button { class: "admin-btn danger admin-btn-sm", onclick: move |_| {
                                        let init = init_cancel.clone();
                                        let bid = cancel_booking.id.clone();
                                        spawn(async move {
                                            let qid = booking_quest_id.read().clone();
                                            if qid.is_empty() { error.set("Не найден квест для отмены".into()); return; }
                                            match call_admin("PUT", &format!("/admin/quests/{qid}/bookings/{bid}/cancel"), Some(serde_json::json!({})), init, telegram_id).await {
                                                Ok(_) => { notice.set("Запись отменена".into()); let next = { *reload.read() + 1 }; reload.set(next); booking_rows.set(Vec::new()); }
                                                Err(message) => error.set(message),
                                            }
                                        });
                                    }, "Отменить" }
                                }
                            } }
                        }
                    }
                }
            }

            if let Some(draft) = quest_draft.read().clone() {
                div { style: "position:fixed;inset:0;z-index:1100;background:rgba(0,0,0,.85);display:flex;align-items:center;justify-content:center;padding:14px;", onclick: move |_| quest_draft.set(None),
                    div { class: "admin-card", style: "width:min(100%,520px);max-height:90vh;overflow:auto;", onclick: move |e: Event<MouseData>| e.stop_propagation(),
                        div { class: "admin-modal-title", if draft.id.is_some() { "Редактировать квест" } else { "Новый квест" } }
                        label { style: LABEL, "Название" }
                        input { style: INPUT, value: "{draft.title}", oninput: move |e| if let Some(value) = quest_draft.write().as_mut() { value.title = e.value(); } }
                        label { style: LABEL, "Название (EN) — покажется англоязычным гостям" }
                        input { style: INPUT, value: "{draft.title_en}", oninput: move |e| if let Some(value) = quest_draft.write().as_mut() { value.title_en = e.value(); } }
                        label { style: LABEL, "Описание: маршрут, что увидит участник" }
                        textarea { style: "{INPUT}min-height:110px;resize:vertical;", value: "{draft.description}", oninput: move |e| if let Some(value) = quest_draft.write().as_mut() { value.description = e.value(); } }
                        label { style: LABEL, "Описание (EN)" }
                        textarea { style: "{INPUT}min-height:80px;resize:vertical;", value: "{draft.description_en}", oninput: move |e| if let Some(value) = quest_draft.write().as_mut() { value.description_en = e.value(); } }
                        div { style: "display:flex;gap:10px;",
                            div { style: "flex:1;",
                                label { style: LABEL, "Длительность (минуты)" }
                                input { r#type: "number", style: INPUT, value: "{draft.duration_minutes}", oninput: move |e| if let Some(value) = quest_draft.write().as_mut() { value.duration_minutes = e.value(); } }
                            }
                            div { style: "flex:1;",
                                label { style: LABEL, "Сложность: easy / medium / hard" }
                                input { style: INPUT, value: "{draft.difficulty}", oninput: move |e| if let Some(value) = quest_draft.write().as_mut() { value.difficulty = e.value(); } }
                            }
                        }
                        div { style: "display:flex;gap:10px;",
                            div { style: "flex:1;",
                                label { style: LABEL, "Цена в батах (пусто = бесплатно)" }
                                input { r#type: "number", style: INPUT, value: "{draft.price_baht}", oninput: move |e| if let Some(value) = quest_draft.write().as_mut() { value.price_baht = e.value(); } }
                            }
                            div { style: "flex:1;",
                                label { style: LABEL, "Лимит мест (пусто = без лимита)" }
                                input { r#type: "number", style: INPUT, value: "{draft.max_seats}", oninput: move |e| if let Some(value) = quest_draft.write().as_mut() { value.max_seats = e.value(); } }
                            }
                        }
                        label { style: LABEL, "Место сбора" }
                        input { style: INPUT, value: "{draft.meeting_point}", oninput: move |e| if let Some(value) = quest_draft.write().as_mut() { value.meeting_point = e.value(); } }
                        label { style: LABEL, "Условия участия (возраст, обувь, что взять)" }
                        textarea { style: "{INPUT}min-height:70px;resize:vertical;", value: "{draft.conditions}", oninput: move |e| if let Some(value) = quest_draft.write().as_mut() { value.conditions = e.value(); } }
                        label { style: LABEL, "Условия (EN)" }
                        textarea { style: "{INPUT}min-height:60px;resize:vertical;", value: "{draft.conditions_en}", oninput: move |e| if let Some(value) = quest_draft.write().as_mut() { value.conditions_en = e.value(); } }
                        label { style: LABEL, "Фото / афиша" }
                        ImageUpload { image_url: draft.image_url.clone(), on_change: move |url| if let Some(value) = quest_draft.write().as_mut() { value.image_url = url; } }
                        label { style: "{LABEL}display:flex;gap:8px;align-items:center;", input { r#type: "checkbox", checked: draft.is_active, onchange: move |e| if let Some(value) = quest_draft.write().as_mut() { value.is_active = e.checked(); } } "Активен и виден участникам" }
                        div { style: "display:flex;gap:8px;margin-top:15px;",
                            button { style: "{BUTTON}background:#39ff14;color:#081008;flex:1;", onclick: move |_| {
                                let Some(value) = quest_draft.read().clone() else { return; };
                                if value.title.trim().is_empty() || value.description.trim().is_empty() { error.set("Введите название и описание квеста".into()); return; }
                                let duration = value.duration_minutes.trim().parse::<i64>().unwrap_or(120).max(1);
                                let price = value.price_baht.trim().parse::<f64>().ok().filter(|p| *p >= 0.0);
                                let max_seats = value.max_seats.trim().parse::<i64>().ok().filter(|m| *m >= 1);
                                let title_en = if value.title_en.trim().is_empty() { None } else { Some(value.title_en.trim().to_string()) };
                                let description_en = if value.description_en.trim().is_empty() { None } else { Some(value.description_en.trim().to_string()) };
                                let conditions = if value.conditions.trim().is_empty() { None } else { Some(value.conditions.trim().to_string()) };
                                let conditions_en = if value.conditions_en.trim().is_empty() { None } else { Some(value.conditions_en.trim().to_string()) };
                                let meeting_point = if value.meeting_point.trim().is_empty() { None } else { Some(value.meeting_point.trim().to_string()) };
                                let image_url = if value.image_url.trim().is_empty() { None } else { Some(value.image_url.trim().to_string()) };
                                let difficulty = if value.difficulty.trim().is_empty() { "easy".to_string() } else { value.difficulty.trim().to_string() };
                                let init = init_for_save.clone();
                                spawn(async move {
                                    let body = serde_json::json!({
                                        "title": value.title, "title_en": title_en,
                                        "description": value.description, "description_en": description_en,
                                        "duration_minutes": duration, "difficulty": difficulty,
                                        "price_baht": price, "image_url": image_url,
                                        "conditions": conditions, "conditions_en": conditions_en,
                                        "meeting_point": meeting_point, "max_seats": max_seats,
                                        "is_active": value.is_active,
                                    });
                                    let (method, path) = value.id.clone().map(|id| ("PUT", format!("/admin/quests/{id}"))).unwrap_or_else(|| ("POST", "/admin/quests".into()));
                                    match call_admin(method, &path, Some(body), init, telegram_id).await {
                                        Ok(_) => { quest_draft.set(None); notice.set("Квест сохранён".into()); let next = { *reload.read() + 1 }; reload.set(next); }
                                        Err(message) => error.set(message),
                                    }
                                });
                            }, "Сохранить" }
                            button { style: "{BUTTON}background:#303044;color:white;", onclick: move |_| quest_draft.set(None), "Отмена" }
                        }
                    }
                }
            }
        }
    }
}
