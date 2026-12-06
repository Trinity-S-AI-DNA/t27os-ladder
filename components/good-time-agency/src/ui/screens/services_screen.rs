//! TURBOTBOT — услуги

use crate::trios::core::Lang;
use crate::trios::i18n::{
    t, T_TURBOTBOT_REQUEST_SERVICE, T_TURBOTBOT_SERVICES_SUBTITLE, T_TURBOTBOT_SERVICES_TITLE,
};
use crate::ui::components::bottom_nav::BottomNav;
use crate::ui::lang::current_lang;
use crate::ui::routes::Route;
use crate::ui::theme::BrandBar;
use dioxus::prelude::*;

#[component]
pub fn ServicesScreen() -> Element {
    let lang = current_lang();
    let title = t(lang, T_TURBOTBOT_SERVICES_TITLE);
    let subtitle = t(lang, T_TURBOTBOT_SERVICES_SUBTITLE);

    let items = [
        (
            "Домашние услуги",
            "Home services",
            "Уборка, стирка, готовка, закупки, транспорт",
            "Cleaning, laundry, cooking, shopping, transport",
        ),
        (
            "Бизнес-услуги",
            "Business services",
            "Офисы, мероприятия, поставки, управление объектами",
            "Offices, events, supplies, facility management",
        ),
        (
            "Персональные услуги",
            "Personal services",
            "Ассистент, поручения, питомцы, путешествия",
            "Assistant, errands, pets, travel",
        ),
        (
            "Технические услуги",
            "Tech services",
            "Умный дом, IT-поддержка, ремонт, безопасность",
            "Smart home, IT support, repair, security",
        ),
        (
            "VIP-услуги",
            "VIP services",
            "Дворецкий, менеджер образа жизни, экстренная помощь",
            "Butler, lifestyle manager, emergency assistance",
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
                for (ru, en, desc_ru, desc_en) in items {
                    div {
                        class: "obj-card",
                        style: "background:var(--card);border:1px solid var(--border);border-radius:12px;overflow:hidden;display:flex;flex-direction:column;cursor:pointer;",
                        div {
                            style: "flex:1;padding:12px 12px 0;",
                            div { style: "font-size:14px;font-weight:700;color:var(--text);margin-bottom:6px;", { if lang == Lang::Russian { ru } else { en } } }
                            div { style: "font-size:12px;color:var(--text2);margin-bottom:12px;", { if lang == Lang::Russian { desc_ru } else { desc_en } } }
                        }
                        button { class: "obj-btn", onclick: move |_| { let nav = navigator(); nav.push(Route::Application {}); }, "{t(lang, T_TURBOTBOT_REQUEST_SERVICE)}" }
                    }
                }
            }
            BottomNav {}
        }
    }
}
