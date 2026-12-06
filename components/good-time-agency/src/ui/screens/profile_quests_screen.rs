//! Participant-facing list and memory archive for profile quests.

use crate::ui::api::context::api_base_url;
use crate::ui::telegram::{use_telegram_init_data, HapticNotification, TelegramApp};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use dioxus::prelude::*;
use qrcode::QrCode;
use serde::Deserialize;

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
struct QuestStage {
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
    completed_at: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
struct QuestCard {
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
    completed_stages: usize,
    #[serde(default)]
    total_stages: usize,
    #[serde(default)]
    next_stage_order: Option<i32>,
    /// A gated quest this player has not entered yet: the card invites them
    /// to type the opening word instead of showing stage progress.
    #[serde(default)]
    locked: bool,
    #[serde(default)]
    stages: Vec<QuestStage>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
struct QuestLists {
    #[serde(default)]
    active: Vec<QuestCard>,
    #[serde(default)]
    completed: Vec<QuestCard>,
}

fn copy(ru: &'static str, en: &'static str) -> &'static str {
    match crate::ui::lang::current_lang() {
        crate::trios::core::Lang::English => en,
        _ => ru,
    }
}

/// Admin content arrives in both languages; an empty English text falls back
/// to the Russian one, exactly like the catalog.
fn localized(ru: &str, en: &str) -> String {
    crate::ui::lang::localized(ru, Some(en))
}

#[component]
pub fn ProfileQuestsScreen(preselect: Option<i64>) -> Element {
    let init_data = use_telegram_init_data();
    let mut lists = use_signal(QuestLists::default);
    let mut loading = use_signal(|| true);
    let mut error = use_signal(String::new);
    let mut selected = use_signal(|| None::<i64>);
    let mut code_word = use_signal(String::new);
    let mut result = use_signal(String::new);
    let mut unlocking = use_signal(|| false);
    let mut reload = use_signal(|| 0u32);
    // QR block visibility inside the opened quest's dialog.
    let mut show_qr = use_signal(|| false);
    // A deep link (`/quests/{id}`) preselects exactly once — re-fetches after
    // unlocking a stage must not yank the dialog open again.
    let mut preselect_applied = use_signal(|| false);

    let init_for_load = init_data.clone();
    let _ = use_resource(move || {
        let init = init_for_load.clone();
        let _ = *reload.read();
        async move {
            loading.set(true);
            let url = format!("{}/api/profile-quests", api_base_url());
            match crate::ui::api::http::fetch_text_authed_full(&url, &init).await {
                Ok((status, body)) if (200..300).contains(&status) => {
                    match serde_json::from_str::<QuestLists>(&body) {
                        Ok(value) => {
                            lists.set(value);
                            error.set(String::new());
                        }
                        Err(_) => error.set(
                            copy(
                                "Не удалось прочитать список квестов",
                                "Could not read the quest list",
                            )
                            .into(),
                        ),
                    }
                }
                Ok((status, _)) => error.set(crate::trios::api_errors::friendly_response_error(
                    crate::ui::lang::current_lang(),
                    status,
                )),
                Err(_) => error.set(crate::trios::api_errors::friendly_response_error(
                    crate::ui::lang::current_lang(),
                    0,
                )),
            }
            loading.set(false);
        }
    });

    let snapshot = lists.read().clone();
    let opened = selected.read().and_then(|id| {
        snapshot
            .active
            .iter()
            .chain(snapshot.completed.iter())
            .find(|q| q.id == id)
            .cloned()
    });
    // Localised once here, not inside the dialog branch: an rsx child block is
    // a lazily re-evaluated closure, and building Strings there from `opened`
    // would move captures it needs on every evaluation.
    let opened_title = opened
        .as_ref()
        .map(|q| localized(&q.title, &q.title_en))
        .unwrap_or_default();
    let opened_description = opened
        .as_ref()
        .map(|q| localized(&q.description, &q.description_en))
        .unwrap_or_default();
    let opened_completed = opened
        .as_ref()
        .map(|q| q.completed_stages >= q.total_stages && q.total_stages > 0)
        .unwrap_or(false);

    // Deep-link landing: open the referenced quest's dialog once its list has
    // arrived. `preselect` is Copy, so the effect closure borrows nothing.
    use_effect(move || {
        if *preselect_applied.read() || *loading.read() {
            return;
        }
        let Some(want) = preselect else { return };
        let now = lists.read();
        if now
            .active
            .iter()
            .chain(now.completed.iter())
            .any(|q| q.id == want)
        {
            selected.set(Some(want));
            preselect_applied.set(true);
        }
    });

    // The QR encodes the personal invite link — scanning it attributes the
    // join to this player, same as the prepared share card does. Computed
    // outside rsx: a dialog child block is a re-evaluated closure and must not
    // move these captures.
    let qr_block = if *show_qr.read() {
        opened.as_ref().map(|q| {
            let my_tid = TelegramApp::init().get_user_id();
            let link = crate::ui::share::quest_deep_link(q.id, my_tid);
            let data_uri = QrCode::new(link.as_bytes())
                .ok()
                .map(|code| {
                    let svg = code
                        .render::<qrcode::render::svg::Color>()
                        .min_dimensions(280, 280)
                        .dark_color(qrcode::render::svg::Color("#39ff14"))
                        .light_color(qrcode::render::svg::Color("#0f0f1a"))
                        .quiet_zone(true)
                        .build();
                    format!(
                        "data:image/svg+xml;base64,{}",
                        STANDARD.encode(svg.as_bytes())
                    )
                })
                .unwrap_or_default();
            let qr_alt = copy("QR-код ссылки на квест", "QR code of the quest link");
            (link, data_uri, qr_alt)
        })
    } else {
        None
    };

    let card_style = "background:var(--card);border-radius:14px;overflow:hidden;margin-bottom:14px;box-shadow:0 4px 12px rgba(0,0,0,0.1);cursor:pointer;border:1px solid #e2e8f0;";
    let init_for_unlock = init_data.clone();
    rsx! {
        div { style: "min-height:100vh;background:var(--card);color:var(--text2);padding:18px 14px calc(96px + env(safe-area-inset-bottom));",
            div { style: "display:flex;align-items:center;gap:12px;margin-bottom:18px;",
                // The ТЗ's exit door. A back arrow is wrong here: a quest deep
                // link lands with no history to go back to, so `go_back` would
                // do nothing for exactly the visitor the link brought in.
                button { style: "height:44px;padding:0 16px;border-radius:22px;border:1px solid #e2e8f0;background:var(--bg2);color:var(--text2);font-size:13px;font-weight:700;white-space:nowrap;", onclick: move |_| { navigator().push(crate::ui::routes::Route::Catalog {}); }, "🏠 {copy(\"Главное меню\", \"Main menu\")}" }
                div {
                    h1 { style: "font-size:25px;margin:0;font-weight:800;", "{copy(\"Квесты\", \"Quests\")}" }
                    p { style: "margin:4px 0 0;color:#9292a5;font-size:13px;", "{copy(\"Истории, которые открываются шаг за шагом\", \"Stories unlocked one stage at a time\")}" }
                }
            }

            if *loading.read() {
                p { style: "text-align:center;color:#9292a5;padding:36px 0;", "{copy(\"Загружаем квесты…\", \"Loading quests…\")}" }
            } else if !error.read().is_empty() {
                div { style: "border:1px solid #ff5d6c;background:#2a151d;border-radius:12px;padding:14px;color:#ff9aa4;", "{error}" }
            } else {
                section {
                    h2 { style: "font-size:14px;letter-spacing:1px;text-transform:uppercase;color:#39ff14;margin:0 0 10px;", "{copy(\"Активные\", \"Active\")} · {snapshot.active.len()}" }
                    if snapshot.active.is_empty() {
                        p { style: "color:#9292a5;font-size:14px;margin:0 0 24px;", "{copy(\"Сейчас активных квестов нет\", \"No active quests right now\")}" }
                    }
                    for quest in snapshot.active.iter() {
                        {
                            let quest_id = quest.id;
                            let title = localized(&quest.title, &quest.title_en);
                            let description = localized(&quest.description, &quest.description_en);
                            rsx! { article { key: "active-{quest_id}", style: card_style, onclick: move |_| { code_word.set(String::new()); result.set(String::new()); selected.set(Some(quest_id)); },
                                if !quest.image_url.trim().is_empty() { img { src: "{quest.image_url}", alt: "{title}", style: "width:100%;aspect-ratio:16/9;object-fit:cover;display:block;" } }
                                div { style: "padding:14px 15px;",
                                    h3 { style: "font-size:18px;margin:0 0 7px;font-weight:800;", "{title}" }
                                    p { style: "font-size:14px;line-height:1.5;margin:0;white-space:pre-wrap;color:#dedee7;", "{description}" }
                                    if quest.locked {
                                        div { style: "margin-top:11px;color:#ffb300;font-size:12px;font-weight:700;", "🔐 {copy(\"Квест закрыт — нужно кодовое слово\", \"Quest is locked — code word needed\")}" }
                                    } else {
                                        div { style: "margin-top:11px;color:#39ff14;font-size:12px;font-weight:700;", "{copy(\"Этап\", \"Stage\")} {quest.completed_stages + 1} / {quest.total_stages}" }
                                    }
                                }
                            } }
                        }
                    }
                }

                section { style: "margin-top:26px;",
                    h2 { style: "font-size:14px;letter-spacing:1px;text-transform:uppercase;color:#ffb300;margin:0 0 10px;", "{copy(\"Завершённые\", \"Completed\")} · {snapshot.completed.len()}" }
                    if snapshot.completed.is_empty() {
                        p { style: "color:#9292a5;font-size:14px;", "{copy(\"Здесь появятся пройденные квесты\", \"Completed quests will stay here\")}" }
                    }
                    for quest in snapshot.completed.iter() {
                        {
                            let quest_id = quest.id;
                            let title = localized(&quest.title, &quest.title_en);
                            let description = localized(&quest.description, &quest.description_en);
                            rsx! { article { key: "done-{quest_id}", style: card_style, onclick: move |_| { result.set(String::new()); selected.set(Some(quest_id)); },
                                if !quest.image_url.trim().is_empty() { img { src: "{quest.image_url}", alt: "{title}", style: "width:100%;aspect-ratio:16/9;object-fit:cover;display:block;filter:saturate(.82);" } }
                                div { style: "padding:14px 15px;",
                                    div { style: "display:flex;justify-content:space-between;gap:10px;align-items:start;",
                                        h3 { style: "font-size:18px;margin:0 0 7px;font-weight:800;", "{title}" }
                                        span { style: "color:#39ff14;font-size:18px;", "✓" }
                                    }
                                    p { style: "font-size:14px;line-height:1.5;margin:0;color:#dedee7;", "{description}" }
                                    div { style: "margin-top:10px;color:#9292a5;font-size:12px;", "{copy(\"Открыть воспоминания\", \"Open memories\")}" }
                                }
                            } }
                        }
                    }
                }
            }

            if let Some(quest) = opened {
                div { role: "dialog", "aria-modal": "true", style: "position:fixed;inset:0;z-index:980;background:rgba(6,6,12,.88);padding:14px;display:flex;align-items:center;justify-content:center;", onclick: move |_| selected.set(None),
                    div { style: "width:min(100%,430px);max-height:88vh;overflow-y:auto;background:#171721;border:1px solid #3c3c50;border-radius:16px;box-shadow:0 18px 50px rgba(0,0,0,.55);", onclick: move |e: Event<MouseData>| e.stop_propagation(),
                        if !quest.image_url.trim().is_empty() { img { src: "{quest.image_url}", alt: "{opened_title}", style: "width:100%;aspect-ratio:16/9;object-fit:cover;display:block;" } }
                        div { style: "padding:17px;",
                            div { style: "display:flex;justify-content:space-between;gap:12px;",
                                h2 { style: "font-size:21px;margin:0 0 6px;", "{opened_title}" }
                                button { style: "border:0;background:transparent;color:var(--text-secondary);font-size:24px;", onclick: move |_| selected.set(None), "×" }
                            }
                            p { style: "font-size:14px;color:#b4b4c2;line-height:1.5;margin:0 0 16px;white-space:pre-wrap;", "{opened_description}" }
                            { // Precompute per-render locals; the closures below re-run.
                              let share_quest_id = quest.id;
                              rsx! {
                                div { style: "display:flex;gap:10px;margin:0 0 16px;",
                                    button { style: "flex:1;height:46px;border:1px solid #39ff14;border-radius:10px;background:#2d4a2d;color:#d6ffd6;font-weight:700;font-size:14px;", onclick: move |_| {
                                        crate::ui::share::share_quest(share_quest_id);
                                    }, "📣 {copy(\"Пригласить друга / Поделиться\", \"Invite a friend / Share\")}" }
                                    button { style: "width:46px;height:46px;border:1px solid #4a4a60;border-radius:10px;background:var(--bg2);color:#39ff14;font-size:18px;", aria_label: "{copy(\"Показать QR-код квеста\", \"Show quest QR code\")}", onclick: move |_| { let next = !*show_qr.read(); show_qr.set(next); }, "📱" }
                                }
                                if let Some((link, data_uri, qr_alt)) = qr_block {
                                    div { style: "background:var(--bg2);border:1px dashed #39ff14;border-radius:12px;padding:14px;margin:0 0 16px;text-align:center;",
                                        if data_uri.is_empty() {
                                            p { style: "color:#ff6f7d;font-size:13px;margin:0;", "{copy(\"Не удалось построить QR-код\", \"Could not build the QR code\")}" }
                                        } else {
                                            img { src: "{data_uri}", alt: "{qr_alt}", style: "width:240px;height:240px;display:block;margin:0 auto 8px;background:#0f0f1a;border-radius:12px;padding:10px;box-shadow:0 6px 18px rgba(0,0,0,0.35);border:1px solid #2a2a3a;" }
                                        }
                                        p { style: "color:#9292a5;font-size:11px;margin:0;word-break:break-all;", "{copy(\"Ссылка на квест — сканируй или скопируй\", \"Quest link — scan or copy\")}" }
                                        p { style: "color:#dedee7;font-size:12px;margin:6px 0 0;word-break:break-all;", "{link}" }
                                    }
                                }
                              }
                            }
                            for stage in quest.stages.iter() {
                                {
                                let stage_title = localized(&stage.title, &stage.title_en);
                                let stage_body = localized(&stage.body, &stage.body_en);
                                rsx! { div { key: "stage-{stage.id}", style: "margin:12px 0;background:var(--bg2);border:1px solid #e2e8f0;border-radius:12px;overflow:hidden;",
                                    if !stage.image_url.trim().is_empty() { img { src: "{stage.image_url}", alt: "{stage_title}", style: "width:100%;aspect-ratio:16/9;object-fit:cover;display:block;" } }
                                    div { style: "padding:13px;",
                                        div { style: "font-size:11px;color:#9292a5;margin-bottom:4px;", "{copy(\"Этап\", \"Stage\")} {stage.stage_order}" }
                                        h3 { style: "font-size:17px;margin:0 0 6px;font-weight:800;", "{stage_title}" }
                                        p { style: "font-size:14px;line-height:1.5;margin:0;white-space:pre-wrap;", "{stage_body}" }
                                        if stage.completed_at.is_some() { div { style: "color:#39ff14;font-size:12px;margin-top:9px;font-weight:700;", "✓ {copy(\"Пройдено\", \"Completed\")}" } }
                                    }
                                }
                                }
                                }
                            }
                            if !opened_completed {
                                if quest.locked {
                                    div { style: "margin-top:14px;color:#ffb300;font-size:13px;font-weight:800;", "🔐 {copy(\"Квест закрыт кодовым словом\", \"This quest is locked with a code word\")}" }
                                    label { style: "display:block;font-size:12px;color:#9292a5;margin:15px 0 6px;", "{copy(\"Кодовое слово квеста\", \"Quest code word\")}" }
                                } else {
                                    if let Some(order) = quest.next_stage_order {
                                        div { style: "margin-top:14px;color:#39ff14;font-size:13px;font-weight:800;", "🔐 {copy(\"Откройте этап\", \"Unlock stage\")} {order}" }
                                    }
                                    label { style: "display:block;font-size:12px;color:#9292a5;margin:15px 0 6px;", "{copy(\"Кодовое слово следующего этапа\", \"Next stage code word\")}" }
                                }
                                input { r#type: "password", autocomplete: "off", value: "{code_word}", placeholder: "••••••••", style: "box-sizing:border-box;width:100%;height:48px;border-radius:10px;border:1px solid #4a4a60;background:var(--bg2);color:var(--text2);padding:0 13px;font-size:16px;", oninput: move |e| code_word.set(e.value()), onkeydown: move |e| if e.key() == Key::Enter { e.prevent_default(); } }
                                if !result.read().is_empty() { p { style: if result.read().starts_with('✓') { "color:#39ff14;font-size:13px;" } else { "color:#ff6f7d;font-size:13px;" }, "{result}" } }
                                button { disabled: *unlocking.read() || code_word.read().trim().is_empty(), style: "width:100%;height:50px;border:0;border-radius:10px;background:#39ff14;color:#091008;font-weight:800;font-size:15px;margin-top:10px;", onclick: move |_| {
                                    let id = quest.id;
                                    let entering = quest.locked;
                                    let init = init_for_unlock.clone();
                                    let word = code_word.read().clone();
                                    spawn(async move {
                                        unlocking.set(true);
                                        // Same dialog, two doors: the quest's own
                                        // gate first, then one word per stage.
                                        let action = if entering { "enter" } else { "unlock" };
                                        let url = format!("{}/api/profile-quests/{id}/{action}", api_base_url());
                                        let body = serde_json::json!({"code_word": word}).to_string();
                                        match crate::ui::api::http::post_json_authed(&url, &init, &body).await {
                                            Ok(text) => {
                                                let value: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
                                                if value.get("success").and_then(|v| v.as_bool()) == Some(true) {
                                                    result.set(format!("✓ {}", if entering { copy("Квест открыт", "Quest opened") } else { copy("Этап открыт", "Stage unlocked") }));
                                                    code_word.set(String::new());
                                                    TelegramApp::init().haptic_notification(HapticNotification::Success);
                                                    let next = { *reload.read() + 1 };
                                                    reload.set(next);
                                                } else {
                                                    result.set(copy("Неверное кодовое слово", "Wrong code word").into());
                                                    TelegramApp::init().haptic_notification(HapticNotification::Error);
                                                }
                                            }
                                            Err(_) => result.set(copy("Не удалось проверить слово. Попробуйте ещё раз.", "Could not check the word. Try again.").into()),
                                        }
                                        unlocking.set(false);
                                    });
                                }, if *unlocking.read() { "…" } else if quest.locked { "{copy(\"Открыть квест\", \"Open the quest\")}" } else { "{copy(\"Открыть следующий этап\", \"Unlock next stage\")}" } }
                            }
                        }
                    }
                }
            }
        }
    }
}
