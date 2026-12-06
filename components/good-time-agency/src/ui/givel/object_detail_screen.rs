//! GIVEL PHUKET — детальная страница объекта недвижимости.

use crate::trios::core::Lang;
use crate::ui::api::context::api_base_url;
use crate::ui::api::local_client::LocalClient;
use crate::ui::components::bottom_nav::BottomNav;
use crate::ui::lang::current_lang;
use crate::ui::routes::Route;
use crate::ui::theme::BrandBar;
use dioxus::prelude::*;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct GivelObject {
    pub id: String,
    pub name: String,
    pub district: String,
    pub r#type: String,
    pub deal: String,
    pub price_min: f64,
    pub price_max: f64,
    pub rooms: String,
    pub area: String,
    pub deadline: String,
    pub sea_km: f64,
    pub photo_url: String,
}

fn format_thb(v: f64) -> String {
    let rounded = v as i64;
    let mut s = rounded.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 { out.insert(0, ' '); }
        out.insert(0, c);
    }
    out + " THB"
}

fn fmt_price(min: f64, max: f64) -> String {
    if min == 0.0 { "цена по запросу".to_string() } else {
        format!("{} – {} THB", format_thb(min), format_thb(max))
    }
}

#[component]
fn InfoCard(label: &'static str, value: String, color: &'static str) -> Element {
    rsx! {
        div {
            style: "background:#ffffff;border:2px solid #e2e8f0;border-radius:12px;padding:14px;box-shadow:0 4px 12px rgba(0,0,0,0.06);",
            div { style: "font-size:11px;color:#64748b;font-weight:700;text-transform:uppercase;letter-spacing:1px;margin-bottom:6px;", "{label}" }
            div { style: "font-size:16px;font-weight:900;color:{color};", "{value}" }
        }
    }
}

#[component]
pub fn ObjectDetailScreen() -> Element {
    let lang = current_lang();
    let nav = navigator();

    let mut obj = use_signal(|| Option::<GivelObject>::None);
    let mut loading = use_signal(|| true);

    use_effect(move || {
        let mut obj = obj.clone();
        let mut loading = loading.clone();
        spawn(async move {
            let url = format!("{}/assets/givel/catalog_index.json", api_base_url());
            match LocalClient::new().get(&url).send().await {
                Ok(resp) if resp.status().is_success() => {
                    if let Ok(text) = resp.text().await {
                        if let Ok(arr) = serde_json::from_str::<serde_json::Value>(&text) {
                            if let Some(items) = arr.as_array() {
                                let list: Vec<GivelObject> = items
                                    .iter()
                                    .filter_map(|v| serde_json::from_value(v.clone()).ok())
                                    .collect();
                                if let Some(first) = list.into_iter().next() {
                                    obj.set(Some(first));
                                }
                            }
                        }
                    }
                    loading.set(false);
                }
                _ => {
                    loading.set(false);
                }
            }
        });
    });

    let (title, price_label, district_label, type_label, deal_label, rooms_label, area_label, deadline_label, sea_label, view_btn, contact_btn, back_btn, no_photo): (&str, &str, &str, &str, &str, &str, &str, &str, &str, &str, &str, &str, &str) =
        if lang == Lang::Russian {
            ("Объект недвижимости", "Цена", "Район", "Тип", "Сделка", "Комнаты", "Площадь", "Срок сдачи", "До моря", "Запросить просмотр", "Связаться с менеджером", "← Назад в каталог", "Фото объекта")
        } else {
            ("Property Object", "Price", "District", "Type", "Deal", "Rooms", "Area", "Completion", "To sea", "Request viewing", "Contact manager", "← Back to catalog", "Property photo")
        };

    let obj_opt = obj.read().clone();
    let price_val = obj_opt.as_ref().map(|o| fmt_price(o.price_min, o.price_max)).unwrap_or_else(|| "-".to_string());
    let district_val = obj_opt.as_ref().map(|o| o.district.clone()).unwrap_or_else(|| "-".to_string());
    let type_val = obj_opt.as_ref().map(|o| o.r#type.clone()).unwrap_or_else(|| "-".to_string());
    let deal_val = obj_opt.as_ref().map(|o| o.deal.clone()).unwrap_or_else(|| "-".to_string());
    let rooms_val = obj_opt.as_ref().map(|o| o.rooms.clone()).unwrap_or_else(|| "-".to_string());
    let area_val = obj_opt.as_ref().map(|o| format!("{} кв.м", o.area)).unwrap_or_else(|| "-".to_string());
    let deadline_val = obj_opt.as_ref().map(|o| o.deadline.clone()).unwrap_or_else(|| "-".to_string());
    let sea_val = obj_opt.as_ref().map(|o| format!("{} км", o.sea_km)).unwrap_or_else(|| "-".to_string());
    let name_val = obj_opt.as_ref().map(|o| o.name.clone()).unwrap_or_else(|| "Загрузка…".to_string());
    let photo_val = obj_opt.as_ref().map(|o| crate::ui::screens::catalog_screen::editorial_photo(&o.id)).unwrap_or_default();

    rsx! {
        div {
            class: "app-container",
            style: "min-height:100vh;background:#eef0f3;color:#1c2127;padding-bottom:calc(70px + env(safe-area-inset-bottom));",

            BrandBar { title: "{name_val}", subtitle: "{title}", back_label: "{back_btn}" }

            if *loading.read() {
                div {
                    style: "width:100%;height:260px;background:#f1f5f9;border-radius:16px;margin-bottom:16px;display:flex;align-items:center;justify-content:center;color:#64748b;",
                    "Загрузка фото…"
                }
            } else {
                div {
                    style: "width:100%;height:320px;background:#dfe3e8;margin-bottom:16px;display:flex;align-items:center;justify-content:center;color:#5c6570;",
                    if !photo_val.is_empty() {
                        img { src: "{photo_val}", alt: "", style: "width:100%;height:100%;object-fit:cover;" }
                    } else {
                        "{no_photo}"
                    }
                }
            }

            div {
                style: "padding:0 16px 24px;",
                div {
                    style: "display:grid;grid-template-columns:1fr 1fr;gap:12px;margin-bottom:16px;",
                    InfoCard { label: price_label, value: price_val, color: "#2a3138" }
                    InfoCard { label: district_label, value: district_val, color: "#5c6570" }
                    InfoCard { label: type_label, value: type_val, color: "#5c6570" }
                    InfoCard { label: deal_label, value: deal_val, color: "#3e4650" }
                }
                div {
                    style: "display:grid;grid-template-columns:1fr 1fr;gap:12px;margin-bottom:16px;",
                    InfoCard { label: rooms_label, value: rooms_val, color: "#0f172a" }
                    InfoCard { label: area_label, value: area_val, color: "#0f172a" }
                    InfoCard { label: deadline_label, value: deadline_val, color: "#0f172a" }
                    InfoCard { label: sea_label, value: sea_val, color: "#0f172a" }
                }

                div {
                    style: "display:flex;gap:8px;margin-top:16px;",
                    button {
                        class: "btn-view",
                        style: "flex:1;",
                        onclick: move |_| { nav.push(Route::Application {}); },
                        "{view_btn}"
                    }
                    button {
                        class: "btn-contact",
                        style: "flex:1;",
                        onclick: move |_| { /* TODO: open contact */ },
                        "{contact_btn}"
                    }
                }
            }

            BottomNav {}
        }
    }
}
