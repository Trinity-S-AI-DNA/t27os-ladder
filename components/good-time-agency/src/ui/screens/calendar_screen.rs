// Calendar screen — Good Time Agency events at Woody Weedpecker and
// other island venues: calendar grid of upcoming events + booking.

use crate::ui::api::context::api_base_url;
use crate::ui::api::http::{fetch_text_full, post_json_authed_idempotent_full};
use crate::ui::components::bottom_nav::BottomNav;
use crate::ui::components::skeleton::{Skeleton, SkeletonShape};
use crate::ui::telegram::{use_telegram_id, use_telegram_init_data};
use chrono::{DateTime, Duration, FixedOffset, Local, Utc};
use dioxus::prelude::*;
use serde_json::Value;

/// One calendar event row: (id, title, description, start_bangkok, is_secret,
/// max_seats, seats_taken, price_baht, image_url).
type EventRow = (
    String,
    String,
    String,
    DateTime<FixedOffset>,
    bool,
    i64,
    i64,
    f64,
    Option<String>,
);

fn bangkok_offset() -> FixedOffset {
    // Shop timezone is Asia/Bangkok, UTC+7 — no DST, so a fixed offset is exact.
    // Asia/Bangkok is UTC+7 year-round; these args are far below the
    // east_opt i32-seconds limit, so the fallback chain is unreachable.
    FixedOffset::east_opt(7 * 3600)
        .unwrap_or_else(|| FixedOffset::east_opt(0).unwrap_or_else(|| FixedOffset::east(0)))
}

fn parse_event_start(raw: &str) -> Option<DateTime<FixedOffset>> {
    DateTime::parse_from_rfc3339(raw).ok()
}

fn format_event_date(dt: &DateTime<FixedOffset>) -> String {
    dt.format("%d.%m").to_string()
}

fn format_event_time(dt: &DateTime<FixedOffset>) -> String {
    dt.format("%H:%M").to_string()
}

fn event_from_value(v: &Value, offset: FixedOffset) -> Option<EventRow> {
    let id = v.get("id").and_then(|s| s.as_str())?.to_string();
    let title = v
        .get("title")
        .and_then(|s| s.as_str())
        .unwrap_or("Событие")
        .to_string();
    let description = v
        .get("description")
        .and_then(|s| s.as_str())
        .unwrap_or("")
        .to_string();
    let start_raw = v.get("starts_at").and_then(|s| s.as_str())?;
    let start = parse_event_start(start_raw)?.with_timezone(&offset);
    let is_secret = v
        .get("is_secret")
        .and_then(|b| b.as_bool())
        .unwrap_or(false);
    let max_seats = v.get("max_seats").and_then(|m| m.as_i64()).unwrap_or(0);
    let seats_taken = v.get("seats_taken").and_then(|m| m.as_i64()).unwrap_or(0);
    let price_baht = v
        .get("price_baht")
        .and_then(|p| p.as_f64())
        .filter(|p| p.is_finite())
        .unwrap_or(0.0);
    let image_url = v
        .get("image_url")
        .and_then(|s| s.as_str())
        .map(|s| s.to_string());
    Some((
        id,
        title,
        description,
        start,
        is_secret,
        max_seats,
        seats_taken,
        price_baht,
        image_url,
    ))
}

#[component]
pub fn CalendarScreen() -> Element {
    let telegram_id = use_telegram_id();
    let init_data = use_telegram_init_data();
    let mut events: Signal<Vec<EventRow>> = use_signal(Vec::new);
    let mut loading = use_signal(|| true);
    let mut error = use_signal(|| None::<String>);
    let mut booked: Signal<std::collections::HashMap<String, bool>> =
        use_signal(std::collections::HashMap::new);

    use_effect(move || {
        spawn(async move {
            let from = Utc::now();
            let to = from + Duration::days(120);
            let url = format!(
                "{}/api/events?from={}&to={}",
                api_base_url(),
                from.to_rfc3339(),
                to.to_rfc3339()
            );
            match fetch_text_full(&url).await {
                Ok((status, body)) if (200..300).contains(&status) => {
                    let parsed: Value = serde_json::from_str(&body).unwrap_or_default();
                    let offset = bangkok_offset();
                    let mut rows: Vec<EventRow> = parsed
                        .get("events")
                        .and_then(|v| v.as_array())
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|v| event_from_value(v, offset))
                                .collect()
                        })
                        .unwrap_or_default();
                    // Soonest first.
                    rows.sort_by_key(|(_, _, _, start, _, _, _, _, _)| *start);
                    events.set(rows);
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
                "📅 Календарь мероприятий"
            }
            p { style: "font-size:13px; color:#64748b; margin:0 0 18px 0;",
                "События в Woody Weedpecker и на других площадках острова"
            }

            if *loading.read() {
                div { style: "display:flex; flex-direction:column; gap:12px;",
                    Skeleton { shape: SkeletonShape::Event, width: Some("100%".into()), height: Some("90".into()) }
                    Skeleton { shape: SkeletonShape::Event, width: Some("100%".into()), height: Some("90".into()) }
                    Skeleton { shape: SkeletonShape::Event, width: Some("100%".into()), height: Some("90".into()) }
                }
            } else if let Some(err) = error.read().clone() {
                div { style: "padding:14px; background:#fee2e2; color:#b91c1c; border-radius:8px; font-size:13px;",
                    "Не удалось загрузить события: {err}"
                }
            } else if events.read().is_empty() {
                div { style: "padding:32px 16px; text-align:center; color:#64748b; font-size:14px;",
                    "События скоро появятся — следите за анонсами"
                }
            } else {
                div { style: "display:flex; flex-direction:column; gap:12px;",
                    for (id, title, description, start, is_secret, max_seats, seats_taken, price_baht, image_url)
                        in events.read().iter().cloned() {
                        div { style: "background:#fff; border:1px solid #e2e8f0; border-radius:12px; padding:14px; display:flex; gap:12px;",
                            // Date badge column
                            div { style: "min-width:56px; text-align:center; flex-shrink:0;",
                                div { style: "font-size:18px; font-weight:700; color:#1f2937;",
                                    "{format_event_date(&start)}"
                                }
                                div { style: "font-size:12px; color:#64748b;",
                                    "{format_event_time(&start)}"
                                }
                            }
                            // Body column
                            div { style: "flex:1; min-width:0;",
                                h3 { style: "font-size:15px; font-weight:600; color:#1f2937; margin:0 0 4px 0;",
                                    if is_secret {
                                        span { "🔒 " }
                                    }
                                    "{title}"
                                }
                                if !description.is_empty() {
                                    p { style: "font-size:12px; color:#64748b; margin:0 0 6px 0; line-height:1.5;",
                                        "{description}"
                                    }
                                }
                                div { style: "display:flex; flex-wrap:wrap; gap:10px; font-size:12px; color:#475569; margin-bottom:10px;",
                                    if is_secret {
                                        span { "🔒 Секретное — по заявке" }
                                    } else if price_baht > 0.0 {
                                        span { "💰 {price_baht} ฿" }
                                    } else {
                                        span { "💰 Бесплатно" }
                                    }
                                    if max_seats > 0 {
                                        span { "👥 {max_seats - seats_taken}/{max_seats} мест" }
                                    }
                                }
                                {
                                    let booked_state = booked.read().get(&id).cloned();
                                    let tid = telegram_id;
                                    let init_snapshot = init_data.clone();
                                    let ev_id = id.clone();
                                    let secret = is_secret;
                                    let seats_left = max_seats.saturating_sub(seats_taken);
                                    match booked_state {
                                        Some(true) => rsx! {
                                            div { style: "padding:8px; background:#dcfce7; color:#15803d; border-radius:8px; font-size:12px; text-align:center;",
                                                if secret {
                                                    "✅ Заявка принята — организатор подтвердит участие"
                                                } else {
                                                    "✅ Вы записаны — детали в «Мои бронирования»"
                                                }
                                            }
                                        },
                                        Some(false) => rsx! {
                                            div { style: "padding:8px; background:#fee2e2; color:#b91c1c; border-radius:8px; font-size:12px; text-align:center;",
                                                "Не удалось записаться — попробуйте ещё раз"
                                            }
                                        },
                                        None => rsx! {
                                            button {
                                                style: "width:100%; padding:9px 14px; background:#1f2937; color:#fff; border:none; border-radius:8px; font-size:13px; font-weight:600; cursor:pointer;",
                                                disabled: tid.is_none() || (!secret && max_seats > 0 && seats_left <= 0),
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
                                                                "cal_{}_{}_{}",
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
                                                            booked.write().insert(ev_id, ok);
                                                        });
                                                    }
                                                },
                                                if tid.is_none() {
                                                    "Откройте через Telegram"
                                                } else if secret {
                                                    "Подать заявку"
                                                } else if max_seats > 0 && seats_left <= 0 {
                                                    "Мест нет — записаться в лист ожидания"
                                                } else {
                                                    "Участвовать"
                                                }
                                            }
                                        },
                                    }
                                }
                            }
                            // Optional thumbnail
                            if let Some(img) = image_url {
                                img { src: "{img}", style: "width:72px; height:72px; object-fit:cover; border-radius:8px; flex-shrink:0;" }
                            }
                        }
                    }
                }
                p { style: "font-size:11px; color:#94a3b8; margin-top:14px; text-align:center;",
                    "Время указано по острову (UTC+7)"
                }
            }
        }
        BottomNav { cart_count: 0 }
    }
}
