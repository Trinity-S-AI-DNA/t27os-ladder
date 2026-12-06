// Secret events screen — closed villa events with limited access.
//
// Members of the Telegram bot see announcements here; the exact location is
// never disclosed until the organizer confirms the application. Submitting an
// application goes through the booking endpoint, which puts confirmation-
// required secret events into `pending_confirmation` state.

use crate::ui::api::context::api_base_url;
use crate::ui::api::http::{fetch_text_full, post_json_authed_idempotent_full};
use crate::ui::components::bottom_nav::BottomNav;
use crate::ui::components::skeleton::{Skeleton, SkeletonShape};
use crate::ui::telegram::{use_telegram_id, use_telegram_init_data};
use chrono::{DateTime, Duration, FixedOffset, Utc};
use dioxus::prelude::*;
use serde_json::Value;

/// One secret announcement row: (id, title, description, start, venue_hint,
/// price_baht, image_url, confirmation_required).
type SecretRow = (
    String,
    String,
    String,
    Option<DateTime<FixedOffset>>,
    Option<String>,
    f64,
    Option<String>,
    bool,
);

fn bangkok_offset() -> FixedOffset {
    // Asia/Bangkok is UTC+7 year-round; these args are far below the
    // east_opt i32-seconds limit, so the fallback chain is unreachable.
    FixedOffset::east_opt(7 * 3600)
        .unwrap_or_else(|| FixedOffset::east_opt(0).unwrap_or_else(|| FixedOffset::east(0)))
}

fn secret_from_value(v: &Value, offset: FixedOffset) -> Option<SecretRow> {
    if !v
        .get("is_secret")
        .and_then(|b| b.as_bool())
        .unwrap_or(false)
    {
        return None;
    }
    let id = v.get("id").and_then(|s| s.as_str())?.to_string();
    let title = v
        .get("title")
        .and_then(|s| s.as_str())
        .unwrap_or("Секретное мероприятие")
        .to_string();
    let description = v
        .get("description")
        .and_then(|s| s.as_str())
        .unwrap_or("")
        .to_string();
    let start = v
        .get("starts_at")
        .and_then(|s| s.as_str())
        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
        .map(|dt| dt.with_timezone(&offset));
    // The venue line is a public hint (e.g. "закрытая вилла на севере"),
    // never the exact address — the backend masks exact location fields for
    // unauthorized viewers.
    let venue_hint = v
        .get("location_text")
        .and_then(|s| s.as_str())
        .map(|s| s.to_string());
    let price_baht = v
        .get("price_baht")
        .and_then(|p| p.as_f64())
        .filter(|p| p.is_finite())
        .unwrap_or(0.0);
    let image_url = v
        .get("image_url")
        .and_then(|s| s.as_str())
        .map(|s| s.to_string());
    let confirmation_required = v
        .get("confirmation_required")
        .and_then(|b| b.as_bool())
        .unwrap_or(false);
    Some((
        id,
        title,
        description,
        start,
        venue_hint,
        price_baht,
        image_url,
        confirmation_required,
    ))
}

#[component]
pub fn SecretEventsScreen() -> Element {
    let telegram_id = use_telegram_id();
    let init_data = use_telegram_init_data();
    let mut announcements: Signal<Vec<SecretRow>> = use_signal(Vec::new);
    let mut loading = use_signal(|| true);
    let mut error = use_signal(|| None::<String>);
    // Application state per event id: None = not submitted,
    // Some(true) = submitted, Some(false) = failed.
    let mut applied: Signal<std::collections::HashMap<String, bool>> =
        use_signal(std::collections::HashMap::new);

    use_effect(move || {
        spawn(async move {
            let from = Utc::now();
            let to = from + Duration::days(120);
            let url = format!(
                "{}/api/events?from={}&to={}",
                api_base_url(),
                urlencoding::encode(&from.to_rfc3339()),
                urlencoding::encode(&to.to_rfc3339())
            );
            match fetch_text_full(&url).await {
                Ok((status, body)) if (200..300).contains(&status) => {
                    let parsed: Value = serde_json::from_str(&body).unwrap_or_default();
                    let offset = bangkok_offset();
                    let mut rows: Vec<SecretRow> = parsed
                        .get("events")
                        .and_then(|v| v.as_array())
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|v| secret_from_value(v, offset))
                                .collect()
                        })
                        .unwrap_or_default();
                    rows.sort_by_key(|(_, _, _, start, _, _, _, _)| *start);
                    announcements.set(rows);
                }
                Ok((status, body)) => {
                    let snippet: String = body.chars().take(120).collect();
                    error.set(Some(format!("HTTP {status}: {snippet}")));
                }
                Err(e) => error.set(Some(e)),
            }
            loading.set(false);
        });
    });

    rsx! {
        div { style: "padding:16px 16px 96px 16px; max-width: 640px; margin: 0 auto;",
            h1 { style: "font-size:22px; font-weight:700; color:#1f2937; margin:0 0 6px 0;",
                "🔒 Секретные мероприятия"
            }
            p { style: "font-size:13px; color:#64748b; margin:0 0 18px 0;",
                "Закрытые вечеринки и встречи на частных виллах. Точная локация открывается только после подтверждения организатором."
            }

            if *loading.read() {
                div { style: "display:flex; flex-direction:column; gap:12px;",
                    Skeleton { shape: SkeletonShape::Card, width: Some("100%".into()), height: Some("160".into()) }
                    Skeleton { shape: SkeletonShape::Card, width: Some("100%".into()), height: Some("160".into()) }
                }
            } else if let Some(err) = error.read().clone() {
                div { style: "padding:14px; background:#fee2e2; color:#b91c1c; border-radius:8px; font-size:13px;",
                    "Не удалось загрузить анонсы: {err}"
                }
            } else if announcements.read().is_empty() {
                div { style: "padding:32px 16px; text-align:center; color:#64748b; font-size:14px;",
                    "Секретные анонсы появятся здесь — они видны только участникам бота"
                }
            } else {
                div { style: "display:flex; flex-direction:column; gap:14px;",
                    for (id, title, description, start, venue_hint, price_baht, image_url, confirmation_required)
                        in announcements.read().iter().cloned() {
                        div { style: "background:#fff; border:1px solid #e2e8f0; border-radius:12px; overflow:hidden;",
                            if let Some(img) = image_url.clone() {
                                img { src: "{img}", style: "width:100%; height:150px; object-fit:cover; display:block;" }
                            }
                            div { style: "padding:14px;",
                                h3 { style: "font-size:16px; font-weight:600; color:#1f2937; margin:0 0 6px 0;",
                                    "🔒 {title}"
                                }
                                if !description.is_empty() {
                                    p { style: "font-size:13px; color:#64748b; margin:0 0 8px 0; line-height:1.5;",
                                        "{description}"
                                    }
                                }
                                div { style: "display:flex; flex-direction:column; gap:4px; font-size:12px; color:#475569; margin-bottom:12px;",
                                    if let Some(d) = start.map(|s| s.format("%d.%m.%Y %H:%M").to_string()) {
                                        span { "📅 {d} (UTC+7)" }
                                    }
                                    if let Some(hint) = venue_hint.clone() {
                                        if !hint.is_empty() {
                                            span { "📍 {hint}" }
                                        } else {
                                            span { "📍 Точная локация — после подтверждения" }
                                        }
                                    } else {
                                        span { "📍 Точная локация — после подтверждения" }
                                    }
                                    if price_baht > 0.0 {
                                        span { "💰 {price_baht} ฿" }
                                    } else {
                                        span { "💰 Условия уточнит организатор" }
                                    }
                                }
                                {
                                    let applied_state = applied.read().get(&id).cloned();
                                    let tid = telegram_id;
                                    let init_snapshot = init_data.clone();
                                    let ev_id = id.clone();
                                    let needs_confirm = confirmation_required;
                                    match applied_state {
                                        Some(true) => rsx! {
                                            div { style: "padding:10px; background:#dcfce7; color:#15803d; border-radius:8px; font-size:13px; text-align:center;",
                                                "✅ Заявка отправлена — организатор подтвердит участие и откроет локацию"
                                            }
                                        },
                                        Some(false) => rsx! {
                                            div { style: "padding:10px; background:#fee2e2; color:#b91c1c; border-radius:8px; font-size:13px; text-align:center;",
                                                "Не удалось отправить заявку — попробуйте ещё раз"
                                            }
                                        },
                                        None => rsx! {
                                            button {
                                                style: "width:100%; padding:10px 14px; background:#1f2937; color:#fff; border:none; border-radius:8px; font-size:14px; font-weight:600; cursor:pointer;",
                                                disabled: tid.is_none(),
                                                onclick: move |_| {
                                                    if let Some(tg) = tid {
                                                        let ev_id = ev_id.clone();
                                                        let init = init_snapshot.clone();
                                                        spawn(async move {
                                                            let base = api_base_url();
                                                            let url = format!(
                                                                "{}/api/events/{}/book",
                                                                base,
                                                                urlencoding::encode(&ev_id)
                                                            );
                                                            let idempotency_key = format!(
                                                                "secret_{}_{}_{}",
                                                                ev_id,
                                                                tg,
                                                                js_sys::Date::now() as u64
                                                            );
                                                            let body = serde_json::json!({
                                                                "telegram_id": tg,
                                                                "seats": 1
                                                            })
                                                            .to_string();
                                                            let ok = matches!(
                                                                post_json_authed_idempotent_full(
                                                                    &url, &init, &idempotency_key, &body
                                                                )
                                                                .await,
                                                                Ok((status, _)) if (200..300).contains(&status)
                                                            );
                                                            applied.write().insert(ev_id, ok);
                                                        });
                                                    }
                                                },
                                                if tid.is_none() {
                                                    "Откройте через Telegram"
                                                } else if needs_confirm {
                                                    "Подать заявку"
                                                } else {
                                                    "Записаться"
                                                }
                                            }
                                        },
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
