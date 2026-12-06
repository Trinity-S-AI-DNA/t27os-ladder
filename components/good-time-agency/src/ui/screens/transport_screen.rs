//! TURBOTBOT — транспортные услуги

use crate::trios::core::Lang;
use crate::trios::i18n::{
    t, T_TURBOTBOT_REQUEST_SERVICE, T_TURBOTBOT_TRANSPORT_SUBTITLE, T_TURBOTBOT_TRANSPORT_TITLE,
};
use crate::ui::components::bottom_nav::BottomNav;
use crate::ui::lang::current_lang;
use crate::ui::routes::Route;
use crate::ui::theme::BrandBar;
use dioxus::prelude::*;

#[component]
pub fn TransportScreen() -> Element {
    let lang = current_lang();
    let title = t(lang, T_TURBOTBOT_TRANSPORT_TITLE);
    let subtitle = t(lang, T_TURBOTBOT_TRANSPORT_SUBTITLE);

    let items = [
        (
            "Транспортные услуги",
            "Transport services",
            "Персональный водитель, трансферы, доставка по городу",
            "Personal driver, transfers, city delivery",
        ),
        (
            "Доставка товаров",
            "Delivery",
            "Персональный водитель, трансферы, доставка по городу",
            "Personal driver, transfers, city delivery",
        ),
        (
            "Личный ассистент",
            "Personal assistant",
            "Персональный водитель, трансферы, доставка по городу",
            "Personal driver, transfers, city delivery",
        ),
    ];

    rsx! {
        div {
            class: "app-container",
            style: "min-height:100vh;background:var(--bg);color:var(--text);padding-bottom:calc(70px + env(safe-area-inset-bottom));",
            BrandBar {}
            div {
                style: "padding:12px 12px 0;",
                div { style: "font-weight:700;font-size:18px;color:var(--text);margin-bottom:8px;", "{title}" }
                div { style: "font-size:13px;color:var(--text2);margin-bottom:12px;", "{subtitle}" }
            }
            div {
                style: "display:grid;grid-template-columns:1fr 1fr;gap:12px;padding:0 12px;",
                for (ru, _en, desc_ru, desc_en) in items {
                    div {
                        class: "obj-card",
                        style: "background:var(--card);border:1px solid var(--border);border-radius:12px;overflow:hidden;display:flex;flex-direction:column;cursor:pointer;",
                        div {
                            style: "flex:1;padding:12px 12px 0;",
                            div { style: "font-size:14px;font-weight:700;color:var(--text);margin-bottom:6px;", "{ru}" }
                            div { style: "font-size:12px;color:var(--text2);line-height:1.4;", { if lang == Lang::Russian { desc_ru } else { desc_en } } }
                        }
                        button {
                            class: "obj-btn",
                            onclick: move |_| { let nav = navigator(); nav.push(Route::Application {}); },
                            "{t(lang, T_TURBOTBOT_REQUEST_SERVICE)}"
                        }
                    }
                }
            }
            BottomNav {}
        }
    }
}
