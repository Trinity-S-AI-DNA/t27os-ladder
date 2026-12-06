// Good Time Agency home — the agency landing.
//
// The bot is built around leisure, events and community: quests, the events
// calendar, secret events, personal bookings and the agency profile.
// The legacy product screens stay reachable by their routes but are no longer
// part of the main user experience.

use crate::ui::api::context::api_base_url;
use crate::ui::api::http::fetch_text_full;
use crate::ui::assets::logo;
use crate::ui::components::bottom_nav::BottomNav;
use crate::ui::components::skeleton::{Skeleton, SkeletonShape};
use crate::ui::lang::localized;
use crate::ui::routes::Route;
use crate::ui::telegram::use_telegram_init_data;
use chrono::{DateTime, FixedOffset, Utc};
use dioxus::prelude::*;

#[derive(Clone, PartialEq)]
struct HomeEvent {
    id: String,
    title: String,
    starts_label: String,
    sort_ts: i64,
    is_secret: bool,
}

fn bangkok_offset() -> FixedOffset {
    FixedOffset::east_opt(7 * 3600)
        .unwrap_or_else(|| FixedOffset::east_opt(0).unwrap_or_else(|| FixedOffset::east(0)))
}

fn event_from_value(v: &serde_json::Value, offset: FixedOffset) -> Option<HomeEvent> {
    let id = v.get("id")?.as_str()?.to_string();
    let title = v
        .get("title")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if title.is_empty() {
        return None;
    }
    let raw = v.get("starts_at").and_then(|x| x.as_str()).unwrap_or("");
    let start = DateTime::parse_from_rfc3339(raw).ok();
    let sort_ts = start
        .map(|s| s.with_timezone(&Utc).timestamp())
        .unwrap_or(i64::MAX);
    let starts_label = start
        .map(|s| s.with_timezone(&offset).format("%d.%m · %H:%M").to_string())
        .unwrap_or_default();
    let is_secret = v
        .get("is_secret")
        .and_then(|x| x.as_bool())
        .unwrap_or(false);
    Some(HomeEvent {
        id,
        title,
        starts_label,
        sort_ts,
        is_secret,
    })
}

#[component]
pub fn AgencyHomeScreen() -> Element {
    let _init = use_telegram_init_data();

    let mut events: Signal<Vec<HomeEvent>> = use_signal(Vec::new);
    let mut loading = use_signal(|| true);
    let mut failed = use_signal(|| false);
    let mut logo_taps = use_signal(|| 0u32);
    let nav = use_navigator();

    let quests_label = localized("Квесты", Some("Quests"));
    let quests_desc = localized(
        "Приключения и маршруты по острову: квадры, тайные пляжи, охота за сокровищами",
        Some("Island adventures and routes: quads, secret beaches, treasure hunts"),
    );
    let calendar_label = localized("Календарь мероприятий", Some("Events calendar"));
    let calendar_desc = localized(
        "Встречи и ивенты в Woody Weedpecker и на других площадках",
        Some("Meetings and events at Woody Weedpecker and other venues"),
    );
    let secret_label = localized("Секретные мероприятия", Some("Secret events"));
    let secret_desc = localized(
        "Закрытые вечеринки на виллах — только для участников бота, подтверждение организатором",
        Some("Closed villa parties — bot members only, confirmed by the organizer"),
    );
    let bookings_label = localized("Мои бронирования", Some("My bookings"));
    let bookings_desc = localized(
        "Ваши записи на квесты и мероприятия в одном месте",
        Some("Your quest and event bookings in one place"),
    );
    let about_label = localized("Об агентстве", Some("About the agency"));
    let about_desc = localized(
        "Кто мы, как работаем и как связаться",
        Some("Who we are, how we work and how to reach us"),
    );
    let subtitle = localized(
        "Доступ к приключениям, интересным людям и необычным мероприятиям на острове Панган",
        Some("Access to adventures, interesting people and unusual events on Koh Phangan"),
    );
    let upcoming_title = localized("Ближайшие события", Some("Upcoming events"));
    let soon_empty = localized(
        "Анонсы скоро появятся — следите за календарём",
        Some("Announcements are coming soon — watch the calendar"),
    );
    let all_events = localized("Все события →", Some("All events →"));
    let secret_badge = localized("Секретное", Some("Secret"));
    let support_label = localized("💬 Связаться с нами", Some("💬 Contact us"));
    let footer_line = localized(
        "Good Time Agency · Панган, Таиланд",
        Some("Good Time Agency · Koh Phangan, Thailand"),
    );

    use_effect(move || {
        spawn(async move {
            let from = Utc::now() - chrono::Duration::hours(2);
            let to = from + chrono::Duration::days(60);
            let url = format!(
                "{}/api/events?from={}&to={}",
                api_base_url(),
                from.to_rfc3339(),
                to.to_rfc3339()
            );
            match fetch_text_full(&url).await {
                Ok((status, body)) if (200..300).contains(&status) => {
                    let parsed: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
                    let offset = bangkok_offset();
                    let mut rows: Vec<HomeEvent> = parsed
                        .get("events")
                        .and_then(|v| v.as_array())
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|v| event_from_value(v, offset))
                                .collect()
                        })
                        .unwrap_or_default();
                    rows.sort_by_key(|e| e.sort_ts);
                    let now_ts = Utc::now().timestamp();
                    let upcoming: Vec<HomeEvent> = rows
                        .iter()
                        .filter(|e| e.sort_ts >= now_ts)
                        .take(3)
                        .cloned()
                        .collect();
                    let chosen = if upcoming.is_empty() {
                        rows.into_iter().take(3).collect()
                    } else {
                        upcoming
                    };
                    events.set(chosen);
                    failed.set(false);
                }
                Ok(_) => failed.set(true),
                Err(_) => failed.set(true),
            }
            loading.set(false);
        });
    });

    let on_logo_tap = move |_| {
        let next = *logo_taps.read() + 1;
        if next >= 5 {
            logo_taps.set(0);
            nav.push(Route::Admin {});
        } else {
            logo_taps.set(next);
        }
    };

    let event_list = events.read().clone();
    let has_events = !event_list.is_empty();

    rsx! {
        div { style: "padding:16px 16px 96px 16px; max-width: 640px; margin: 0 auto;",
            img {
                src: "{logo::MAIN}",
                alt: "Good Time Agency",
                onclick: on_logo_tap,
                style: "display:block;height:96px;width:auto;max-width:70%;margin:6px auto 10px auto;cursor:pointer;",
            }
            h1 { style: "font-size:24px;font-weight:800;color:#16a34a;text-align:center;letter-spacing:2px;margin:0 0 8px 0;",
                "GOOD TIME AGENCY"
            }
            p { style: "font-size:13px;color:#475569;text-align:center;margin:0 0 18px 0;line-height:1.6;",
                "{subtitle}"
            }

            div { style: "display:grid;grid-template-columns:1fr 1fr;gap:10px;margin-bottom:22px;",
                Link {
                    to: Route::Quests {},
                    style: "display:block;background:#fff;border:1px solid #e2e8f0;border-radius:14px;padding:16px;text-decoration:none;grid-column:1 / -1;",
                    div { style: "font-size:24px;", "🧭" }
                    div { style: "font-size:16px;font-weight:700;color:#1f2937;margin-top:6px;", "{quests_label}" }
                    div { style: "font-size:13px;color:#475569;margin-top:4px;line-height:1.5;", "{quests_desc}" }
                }
                Link {
                    to: Route::Calendar {},
                    style: "display:block;background:#fff;border:1px solid #e2e8f0;border-radius:14px;padding:16px;text-decoration:none;",
                    div { style: "font-size:24px;", "📅" }
                    div { style: "font-size:15px;font-weight:700;color:#1f2937;margin-top:6px;", "{calendar_label}" }
                    div { style: "font-size:12px;color:#475569;margin-top:4px;line-height:1.5;", "{calendar_desc}" }
                }
                Link {
                    to: Route::SecretEvents {},
                    style: "display:block;background:#fff;border:1px solid #e2e8f0;border-radius:14px;padding:16px;text-decoration:none;",
                    div { style: "font-size:24px;", "🔒" }
                    div { style: "font-size:15px;font-weight:700;color:#1f2937;margin-top:6px;", "{secret_label}" }
                    div { style: "font-size:12px;color:#475569;margin-top:4px;line-height:1.5;", "{secret_desc}" }
                }
                Link {
                    to: Route::MyBookings {},
                    style: "display:block;background:#fff;border:1px solid #e2e8f0;border-radius:14px;padding:16px;text-decoration:none;",
                    div { style: "font-size:24px;", "🎟" }
                    div { style: "font-size:15px;font-weight:700;color:#1f2937;margin-top:6px;", "{bookings_label}" }
                    div { style: "font-size:12px;color:#475569;margin-top:4px;line-height:1.5;", "{bookings_desc}" }
                }
                Link {
                    to: Route::AboutAgency {},
                    style: "display:block;background:#fff;border:1px solid #e2e8f0;border-radius:14px;padding:16px;text-decoration:none;grid-column:1 / -1;",
                    div { style: "font-size:24px;", "🌿" }
                    div { style: "font-size:15px;font-weight:700;color:#1f2937;margin-top:6px;", "{about_label}" }
                    div { style: "font-size:12px;color:#475569;margin-top:4px;line-height:1.5;", "{about_desc}" }
                }
            }

            div { style: "display:flex;align-items:baseline;justify-content:space-between;margin-bottom:10px;",
                h3 { style: "font-size:16px;font-weight:700;color:#1f2937;margin:0;", "📅 {upcoming_title}" }
                Link { to: Route::Calendar {}, style: "font-size:12px;color:#16a34a;text-decoration:none;font-weight:600;", "{all_events}" }
            }

            if *loading.read() {
                div { style: "margin-bottom:18px;",
                    Skeleton { shape: SkeletonShape::Rectangle, width: Some("100%".into()), height: Some("64".into()) }
                    div { style: "height:8px;", "" }
                    Skeleton { shape: SkeletonShape::Rectangle, width: Some("100%".into()), height: Some("64".into()) }
                }
            } else if *failed.read() {
                div { style: "padding:12px;background:#fee2e2;color:#b91c1c;border-radius:10px;font-size:13px;margin-bottom:18px;",
                    "{soon_empty}"
                }
            } else if !has_events {
                div { style: "padding:14px;background:#f8fafc;border:1px solid #e2e8f0;border-radius:10px;font-size:13px;color:#475569;margin-bottom:18px;",
                    "{soon_empty}"
                }
            } else {
                div { style: "margin-bottom:18px;",
                    {
                        event_list.into_iter().map(|ev| {
                            let eid = ev.id.clone();
                            let eid_key = eid.clone();
                            let etitle = ev.title.clone();
                            let elabel = ev.starts_label.clone();
                            let secret = ev.is_secret;
                            rsx! {
                                Link {
                                    key: "{eid_key}",
                                    to: Route::EventDetail { id: eid },
                                    style: "display:flex;align-items:center;justify-content:space-between;gap:10px;background:#fff;border:1px solid #e2e8f0;border-radius:12px;padding:12px 14px;text-decoration:none;margin-bottom:8px;",
                                    div { style: "min-width:0;",
                                        div { style: "font-size:14px;font-weight:600;color:#1f2937;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;", "{etitle}" }
                                        div { style: "font-size:12px;color:#64748b;margin-top:2px;", "📅 {elabel}" }
                                    }
                                    if secret {
                                        span { style: "font-size:11px;font-weight:700;color:#b45309;background:#fef3c7;border-radius:999px;padding:3px 8px;white-space:nowrap;", "🔒 {secret_badge}" }
                                    }
                                }
                            }
                        })
                    }
                }
            }

            div { style: "text-align:center;margin-top:6px;",
                a { href: "https://t.me/goodtimeagency_support", target: "_blank",
                    style: "display:inline-block;padding:10px 18px;background:#16a34a;color:#fff;border-radius:10px;font-size:13px;font-weight:700;text-decoration:none;",
                    "{support_label}"
                }
                p { style: "font-size:11px;color:#94a3b8;margin-top:14px;", "{footer_line}" }
            }
        }
        BottomNav { cart_count: 0 }
    }
}
