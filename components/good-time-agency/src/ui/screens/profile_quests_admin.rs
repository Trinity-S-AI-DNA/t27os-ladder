//! Admin editor for Profile → Quests.

use super::admin_screen::{admin_token, ImageUpload};
use crate::ui::api::context::api_base_url;
use crate::ui::api::local_client::LocalClient;
use crate::ui::telegram::{use_telegram_id, use_telegram_init_data};
use dioxus::prelude::*;
use serde::Deserialize;

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
struct AdminStage {
    id: i64,
    stage_order: i32,
    #[serde(default)]
    title: String,
    #[serde(default)]
    title_en: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    body_en: String,
    #[serde(default)]
    image_url: String,
    #[serde(default)]
    is_active: bool,
    #[serde(default)]
    code_configured: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
struct AdminQuest {
    id: i64,
    #[serde(default)]
    title: String,
    #[serde(default)]
    title_en: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    description_en: String,
    #[serde(default)]
    image_url: String,
    #[serde(default)]
    is_published: bool,
    #[serde(default)]
    sort_order: i32,
    #[serde(default)]
    unlock_code_configured: bool,
    #[serde(default)]
    stages: Vec<AdminStage>,
}

#[derive(Deserialize)]
struct AdminQuestList {
    #[serde(default)]
    quests: Vec<AdminQuest>,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct QuestDraft {
    id: Option<i64>,
    title: String,
    title_en: String,
    description: String,
    description_en: String,
    image_url: String,
    is_published: bool,
    sort_order: i32,
    /// The word that opens the quest itself. Typed fresh → set; left empty on
    /// edit → keep the current one; `clear_unlock_code` removes the gate.
    unlock_code_word: String,
    clear_unlock_code: bool,
    unlock_code_configured: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct StageDraft {
    id: Option<i64>,
    quest_id: i64,
    title: String,
    title_en: String,
    body: String,
    body_en: String,
    image_url: String,
    code_word: String,
    is_active: bool,
    code_configured: bool,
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
    let url = format!("{}/api/profile-quests{}", api_base_url(), path);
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

#[component]
pub(crate) fn ProfileQuestsAdmin() -> Element {
    let init_data = use_telegram_init_data();
    let telegram_id = admin_telegram_id();
    let mut quests = use_signal(Vec::<AdminQuest>::new);
    let mut loading = use_signal(|| true);
    let mut error = use_signal(String::new);
    let mut notice = use_signal(String::new);
    let mut reload = use_signal(|| 0u32);
    let mut quest_draft = use_signal(|| None::<QuestDraft>);
    let mut stage_draft = use_signal(|| None::<StageDraft>);

    let init_for_load = init_data.clone();
    let _ = use_resource(move || {
        let init = init_for_load.clone();
        let _ = *reload.read();
        async move {
            loading.set(true);
            match call_admin("GET", "/admin", None, init, telegram_id).await {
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

    let init_for_quest_save = init_data.clone();
    let init_for_stage_save = init_data.clone();
    rsx! {
        div {
            div { class: "admin-card-meta", "Квесты из раздела «Профиль». У каждого квеста может быть сколько угодно этапов; следующий этап открывается только своим кодовым словом. Пройденные квесты остаются у участника в архиве." }
            if !notice.read().is_empty() { div { class: "admin-badge success", style: "margin:10px 0;", "{notice}" } }
            if !error.read().is_empty() { div { class: "admin-badge danger", style: "margin:10px 0;", "{error}" } }
            button { class: "admin-btn primary", onclick: move |_| quest_draft.set(Some(QuestDraft { sort_order: quests.read().len() as i32 + 1, ..Default::default() })), "+ Новый квест" }

            if *loading.read() {
                div { class: "admin-empty", "Загрузка…" }
            } else if quests.read().is_empty() {
                div { class: "admin-empty", "Квестов пока нет. Создайте первый и добавьте к нему этапы." }
            } else {
                div { style: "display:flex;flex-direction:column;gap:14px;margin-top:14px;",
                    for quest in quests.read().clone() {
                        {
                            let edit = quest.clone();
                            let delete_id = quest.id;
                            let new_stage_qid = quest.id;
                            let init_delete_quest = init_data.clone();
                            let gate_note = if quest.unlock_code_configured {
                                " · 🔐 вход по кодовому слову"
                            } else {
                                ""
                            };
                            rsx! { div { key: "quest-{quest.id}", class: "admin-card", style: "margin:0;",
                                div { style: "display:flex;gap:12px;align-items:flex-start;",
                                    if !quest.image_url.is_empty() { img { src: "{quest.image_url}", alt: "", style: "width:92px;height:72px;object-fit:cover;border-radius:8px;" } }
                                    div { style: "flex:1;min-width:0;",
                                        div { class: "admin-card-title", style: "margin:0;", "{quest.title}" }
                                        div { class: if quest.is_published { "admin-badge success" } else { "admin-badge" }, if quest.is_published { "Опубликован" } else { "Скрыт" } }
                                        div { class: "admin-card-meta", "Этапов: {quest.stages.len()} · Порядок: {quest.sort_order}{gate_note}" }
                                    }
                                }
                                if !quest.description.is_empty() { p { style: "white-space:pre-wrap;font-size:13px;line-height:1.45;", "{quest.description}" } }
                                div { style: "display:flex;gap:7px;flex-wrap:wrap;margin-top:10px;",
                                    button { class: "admin-btn secondary admin-btn-sm", onclick: move |_| quest_draft.set(Some(QuestDraft { id: Some(edit.id), title: edit.title.clone(), title_en: edit.title_en.clone(), description: edit.description.clone(), description_en: edit.description_en.clone(), image_url: edit.image_url.clone(), is_published: edit.is_published, sort_order: edit.sort_order, unlock_code_configured: edit.unlock_code_configured, ..Default::default() })), "✏️ Квест" }
                                    button { class: "admin-btn primary admin-btn-sm", onclick: move |_| stage_draft.set(Some(StageDraft { quest_id: new_stage_qid, is_active: true, ..Default::default() })), "+ Этап" }
                                    button { class: "admin-btn danger admin-btn-sm", onclick: move |_| {
                                        let init = init_delete_quest.clone();
                                        spawn(async move {
                                            match call_admin("DELETE", &format!("/admin/{delete_id}"), None, init, telegram_id).await {
                                                Ok(_) => { notice.set("Квест удалён".into()); let next = { *reload.read() + 1 }; reload.set(next); }
                                                Err(message) => error.set(message),
                                            }
                                        });
                                    }, "Удалить" }
                                }
                                div { style: "display:flex;flex-direction:column;gap:8px;margin-top:12px;",
                                    for stage in quest.stages.clone() {
                                        {
                                            let edit_stage = stage.clone();
                                            let stage_id = stage.id;
                                            let qid = quest.id;
                                            let init_delete_stage = init_data.clone();
                                            rsx! { div { key: "stage-{stage.id}", style: "display:flex;gap:10px;align-items:center;background:#12121d;border:1px solid #303044;border-radius:8px;padding:9px;",
                                                if !stage.image_url.is_empty() { img { src: "{stage.image_url}", alt: "", style: "width:58px;height:48px;object-fit:cover;border-radius:6px;" } }
                                                div { style: "flex:1;min-width:0;",
                                                    div { style: "font-weight:800;font-size:13px;", "{stage.stage_order}. {stage.title}" }
                                                    div { style: "font-size:11px;color:#9292a5;", if stage.code_configured { "🔐 Код задан" } else { "⚠️ Нет кода" } if !stage.is_active { " · выключен" } }
                                                }
                                                button { class: "admin-btn secondary admin-btn-sm", onclick: move |_| stage_draft.set(Some(StageDraft { id: Some(edit_stage.id), quest_id: qid, title: edit_stage.title.clone(), title_en: edit_stage.title_en.clone(), body: edit_stage.body.clone(), body_en: edit_stage.body_en.clone(), image_url: edit_stage.image_url.clone(), code_word: String::new(), is_active: edit_stage.is_active, code_configured: edit_stage.code_configured })), "✏️" }
                                                button { class: "admin-btn danger admin-btn-sm", onclick: move |_| {
                                                    let init = init_delete_stage.clone();
                                                    spawn(async move {
                                                        match call_admin("DELETE", &format!("/admin/stages/{stage_id}"), None, init, telegram_id).await {
                                                            Ok(_) => { notice.set("Этап удалён".into()); let next = { *reload.read() + 1 }; reload.set(next); }
                                                            Err(message) => error.set(message),
                                                        }
                                                    });
                                                }, "×" }
                                            } }
                                        }
                                    }
                                }
                            } }
                        }
                    }
                }
            }

            if let Some(draft) = quest_draft.read().clone() {
                div { style: "position:fixed;inset:0;z-index:1100;background:rgba(0,0,0,.85);display:flex;align-items:center;justify-content:center;padding:14px;", onclick: move |_| quest_draft.set(None),
                    div { class: "admin-card", style: "width:min(100%,500px);max-height:90vh;overflow:auto;", onclick: move |e: Event<MouseData>| e.stop_propagation(),
                        div { class: "admin-modal-title", if draft.id.is_some() { "Редактировать квест" } else { "Новый квест" } }
                        label { style: LABEL, "Название" }
                        input { style: INPUT, value: "{draft.title}", oninput: move |e| if let Some(value) = quest_draft.write().as_mut() { value.title = e.value(); } }
                        label { style: LABEL, "Название (EN) — покажется англоязычным гостям" }
                        input { style: INPUT, value: "{draft.title_en}", oninput: move |e| if let Some(value) = quest_draft.write().as_mut() { value.title_en = e.value(); } }
                        label { style: LABEL, "Текст под названием" }
                        textarea { style: "{INPUT}min-height:110px;resize:vertical;", value: "{draft.description}", oninput: move |e| if let Some(value) = quest_draft.write().as_mut() { value.description = e.value(); } }
                        label { style: LABEL, "Текст под названием (EN)" }
                        textarea { style: "{INPUT}min-height:80px;resize:vertical;", value: "{draft.description_en}", oninput: move |e| if let Some(value) = quest_draft.write().as_mut() { value.description_en = e.value(); } }
                        label { style: LABEL, if draft.id.is_some() && draft.unlock_code_configured { "Кодовое слово на открытие квеста (пусто = прежнее)" } else { "Кодовое слово на открытие квеста (пусто = квест открыт)" } }
                        input { r#type: "password", autocomplete: "new-password", style: INPUT, value: "{draft.unlock_code_word}", oninput: move |e| if let Some(value) = quest_draft.write().as_mut() { value.unlock_code_word = e.value(); } }
                        if draft.id.is_some() && draft.unlock_code_configured {
                            label { style: "{LABEL}display:flex;gap:8px;align-items:center;", input { r#type: "checkbox", checked: draft.clear_unlock_code, onchange: move |e| if let Some(value) = quest_draft.write().as_mut() { value.clear_unlock_code = e.checked(); } } "Снять кодовое слово — квест откроется всем" }
                        }
                        label { style: LABEL, "Фото / афиша" }
                        ImageUpload { image_url: draft.image_url.clone(), on_change: move |url| if let Some(value) = quest_draft.write().as_mut() { value.image_url = url; } }
                        label { style: "{LABEL}display:flex;gap:8px;align-items:center;", input { r#type: "checkbox", checked: draft.is_published, onchange: move |e| if let Some(value) = quest_draft.write().as_mut() { value.is_published = e.checked(); } } "Опубликован и доступен участникам" }
                        label { style: LABEL, "Порядок в списке" }
                        input { r#type: "number", style: INPUT, value: "{draft.sort_order}", oninput: move |e| if let Ok(order) = e.value().parse() { if let Some(value) = quest_draft.write().as_mut() { value.sort_order = order; } } }
                        div { style: "display:flex;gap:8px;margin-top:15px;",
                            button { style: "{BUTTON}background:#39ff14;color:#081008;flex:1;", onclick: move |_| {
                                let Some(value) = quest_draft.read().clone() else { return; };
                                if value.title.trim().is_empty() { error.set("Введите название квеста".into()); return; }
                                if value.clear_unlock_code && !value.unlock_code_word.trim().is_empty() { error.set("Либо новое слово, либо «снять» — выберите одно".into()); return; }
                                let init = init_for_quest_save.clone();
                                spawn(async move {
                                    let body = serde_json::json!({"title":value.title,"title_en":value.title_en,"description":value.description,"description_en":value.description_en,"image_url":value.image_url,"is_published":value.is_published,"sort_order":value.sort_order,"unlock_code_word":value.unlock_code_word,"clear_unlock_code":value.clear_unlock_code});
                                    let (method,path) = value.id.map(|id| ("PUT",format!("/admin/{id}"))).unwrap_or_else(|| ("POST","/admin".into()));
                                    match call_admin(method,&path,Some(body),init,telegram_id).await {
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

            if let Some(draft) = stage_draft.read().clone() {
                div { style: "position:fixed;inset:0;z-index:1100;background:rgba(0,0,0,.85);display:flex;align-items:center;justify-content:center;padding:14px;", onclick: move |_| stage_draft.set(None),
                    div { class: "admin-card", style: "width:min(100%,500px);max-height:90vh;overflow:auto;", onclick: move |e: Event<MouseData>| e.stop_propagation(),
                        div { class: "admin-modal-title", if draft.id.is_some() { "Редактировать этап" } else { "Новый этап" } }
                        label { style: LABEL, "Заголовок этапа" }
                        input { style: INPUT, value: "{draft.title}", oninput: move |e| if let Some(value) = stage_draft.write().as_mut() { value.title = e.value(); } }
                        label { style: LABEL, "Заголовок этапа (EN)" }
                        input { style: INPUT, value: "{draft.title_en}", oninput: move |e| if let Some(value) = stage_draft.write().as_mut() { value.title_en = e.value(); } }
                        label { style: LABEL, "Текст этапа" }
                        textarea { style: "{INPUT}min-height:120px;resize:vertical;", value: "{draft.body}", oninput: move |e| if let Some(value) = stage_draft.write().as_mut() { value.body = e.value(); } }
                        label { style: LABEL, "Текст этапа (EN)" }
                        textarea { style: "{INPUT}min-height:90px;resize:vertical;", value: "{draft.body_en}", oninput: move |e| if let Some(value) = stage_draft.write().as_mut() { value.body_en = e.value(); } }
                        label { style: LABEL, "Фото этапа" }
                        ImageUpload { image_url: draft.image_url.clone(), on_change: move |url| if let Some(value) = stage_draft.write().as_mut() { value.image_url = url; } }
                        label { style: LABEL, if draft.id.is_some() && draft.code_configured { "Новое кодовое слово (оставьте пустым, чтобы сохранить прежнее)" } else { "Кодовое слово" } }
                        input { r#type: "password", autocomplete: "new-password", style: INPUT, value: "{draft.code_word}", oninput: move |e| if let Some(value) = stage_draft.write().as_mut() { value.code_word = e.value(); } }
                        label { style: "{LABEL}display:flex;gap:8px;align-items:center;", input { r#type: "checkbox", checked: draft.is_active, onchange: move |e| if let Some(value) = stage_draft.write().as_mut() { value.is_active = e.checked(); } } "Этап включён" }
                        div { style: "display:flex;gap:8px;margin-top:15px;",
                            button { style: "{BUTTON}background:#39ff14;color:#081008;flex:1;", onclick: move |_| {
                                let Some(value) = stage_draft.read().clone() else { return; };
                                if value.title.trim().is_empty() || (value.id.is_none() && value.code_word.trim().is_empty()) { error.set("Введите заголовок и кодовое слово".into()); return; }
                                let init = init_for_stage_save.clone();
                                spawn(async move {
                                    let body = serde_json::json!({"title":value.title,"title_en":value.title_en,"body":value.body,"body_en":value.body_en,"image_url":value.image_url,"code_word":value.code_word,"is_active":value.is_active});
                                    let (method,path) = value.id.map(|id| ("PUT",format!("/admin/stages/{id}"))).unwrap_or_else(|| ("POST",format!("/admin/{}/stages",value.quest_id)));
                                    match call_admin(method,&path,Some(body),init,telegram_id).await {
                                        Ok(_) => { stage_draft.set(None); notice.set("Этап сохранён".into()); let next = { *reload.read() + 1 }; reload.set(next); }
                                        Err(message) => error.set(message),
                                    }
                                });
                            }, "Сохранить" }
                            button { style: "{BUTTON}background:#303044;color:white;", onclick: move |_| stage_draft.set(None), "Отмена" }
                        }
                    }
                }
            }
        }
    }
}
