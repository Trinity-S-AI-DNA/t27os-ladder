//! TURBOTBOT CONCIERGE — структурированный опросник из turbobot_concierge.t27

use crate::trios::core::Lang;
use crate::ui::components::bottom_nav::BottomNav;
use crate::ui::concierge_state::{
    generate_request_id_ctx, get_session_seq, next_step, pricing_multiplier, step_valid,
    ConciergeState, ConciergeStep, RequestContext, RequestSurface,
};
use crate::ui::lang::current_lang;
use crate::ui::routes::Route;
use crate::ui::theme::BrandBar;
use crate::ui::turbobot_catalog::{
    pricing_multiplier as catalog_pricing, service_name as catalog_service_name, subservice_name,
    tier_name, urgency_name, ServiceCategory, Tier, Urgency,
};
use dioxus::prelude::*;

#[component]
pub fn ApplicationScreen() -> Element {
    let lang = current_lang();
    let nav = navigator();
    let mut state = use_signal(ConciergeState::default);
    let mut error_msg = use_signal(|| String::new());

    let step_index = state.read().step as u32;
    let total_steps = 8;

    let step_title = match state.read().step {
        ConciergeStep::ServiceType => {
            if lang == Lang::Russian {
                "Тип услуги"
            } else {
                "Service type"
            }
        }
        ConciergeStep::Subservice => {
            if lang == Lang::Russian {
                "Подуслуга"
            } else {
                "Subservice"
            }
        }
        ConciergeStep::Urgency => {
            if lang == Lang::Russian {
                "Срочность"
            } else {
                "Urgency"
            }
        }
        ConciergeStep::Details => {
            if lang == Lang::Russian {
                "Детали"
            } else {
                "Details"
            }
        }
        ConciergeStep::Budget => {
            if lang == Lang::Russian {
                "Бюджет"
            } else {
                "Budget tier"
            }
        }
        ConciergeStep::Preferences => {
            if lang == Lang::Russian {
                "Предпочтения"
            } else {
                "Preferences"
            }
        }
        ConciergeStep::Contact => {
            if lang == Lang::Russian {
                "Контакты"
            } else {
                "Contact"
            }
        }
        ConciergeStep::Confirmation => {
            if lang == Lang::Russian {
                "Подтверждение"
            } else {
                "Confirmation"
            }
        }
        ConciergeStep::Done => {
            if lang == Lang::Russian {
                "Готово"
            } else {
                "Done"
            }
        }
    };

    let handle_next = move |_| {
        let current = state.read().step;
        if !step_valid(&state.read(), current) {
            error_msg.set(if lang == Lang::Russian {
                "Заполните обязательные поля".to_string()
            } else {
                "Fill required fields".to_string()
            });
            return;
        }
        error_msg.set(String::new());
        let next = next_step(current);
        state.write().step = next;
    };

    let handle_back = move |_| {
        let current = state.read().step;
        match current {
            ConciergeStep::ServiceType => {}
            ConciergeStep::Subservice => state.write().step = ConciergeStep::ServiceType,
            ConciergeStep::Urgency => state.write().step = ConciergeStep::Subservice,
            ConciergeStep::Details => state.write().step = ConciergeStep::Urgency,
            ConciergeStep::Budget => state.write().step = ConciergeStep::Details,
            ConciergeStep::Preferences => state.write().step = ConciergeStep::Budget,
            ConciergeStep::Contact => state.write().step = ConciergeStep::Preferences,
            ConciergeStep::Confirmation => state.write().step = ConciergeStep::Contact,
            ConciergeStep::Done => state.write().step = ConciergeStep::Confirmation,
        }
    };

    let is_done = state.read().step == ConciergeStep::Done;

    if is_done {
        let state_read = state.read();
        // Ensure request context exists
        let ctx = if let Some(c) = &state_read.request_context {
            c.clone()
        } else {
            RequestContext {
                surface: RequestSurface::Web,
                seq: get_session_seq(),
            }
        };
        let service_type = state_read.service_type.unwrap_or(0) as u32;
        let service_cat = match service_type {
            0 => ServiceCategory::Home,
            1 => ServiceCategory::Business,
            2 => ServiceCategory::Personal,
            3 => ServiceCategory::Tech,
            4 => ServiceCategory::Vip,
            _ => ServiceCategory::Home,
        };
        let service_name_human = catalog_service_name(service_cat, lang);
        let sub_name = state_read.subservice.as_deref().unwrap_or("");
        let sub_display = if !sub_name.is_empty() {
            subservice_name(sub_name, lang)
        } else {
            ""
        };
        let urgency = match state_read.urgency.unwrap_or(4) {
            0 => Urgency::Immediate,
            1 => Urgency::Today,
            2 => Urgency::Tomorrow,
            3 => Urgency::ThisWeek,
            _ => Urgency::Flexible,
        };
        let urgency_disp = urgency_name(urgency, lang);
        let tier = match state_read.budget.unwrap_or(0) {
            0 => Tier::Basic,
            1 => Tier::Standard,
            2 => Tier::Premium,
            3 => Tier::Vip,
            _ => Tier::Basic,
        };
        let tier_disp = tier_name(tier, lang);
        let mult = catalog_pricing(
            service_type,
            state_read.urgency.unwrap_or(4),
            state_read.budget.unwrap_or(0),
        );
        let request_id = generate_request_id_ctx(&ctx);
        rsx! {
            div { class: "app-container",
                BrandBar { title: if lang == Lang::Russian { "Заявка отправлена" } else { "Request submitted" } }
                div { class: "plain-card",
                    style: "text-align:center;padding:24px;",
                    div { style: "font-weight:600;font-size:18px;margin-bottom:8px;", "{request_id}" }
                    div { style: "font-size:13px;color:var(--text-secondary);margin-bottom:12px;", "{service_name_human}" }
                    if !sub_display.is_empty() {
                        div { style: "font-size:13px;color:var(--text-secondary);margin-bottom:4px;", "{sub_display}" }
                    }
                    div { style: "font-size:13px;color:var(--text-secondary);margin-bottom:4px;", "{urgency_disp} • {tier_disp}" }
                    div { style: "font-size:13px;", if lang == Lang::Russian { "Мультипликатор цены: " } else { "Price multiplier: " } "{mult}" }
                    div { style: "font-size:13px;margin-top:8px;color:var(--text-secondary);", if lang == Lang::Russian { "Менеджер свяжется с вами в ближайшее время." } else { "A manager will contact you shortly." } }
                }
                button {
                    class: "obj-btn",
                    onclick: move |_| { nav.push(Route::Catalog {}); },
                    if lang == Lang::Russian { "Вернуться в каталог" } else { "Back to catalog" }
                }
                BottomNav {}
            }
        }
    } else {
        rsx! {
            div { class: "app-container",
                BrandBar { title: if lang == Lang::Russian { "Консьерж-заявка" } else { "Concierge request" } }
                div { class: "form-card",
                    div { class: "form-body",
                        div { style: "font-size:12px;color:var(--text-secondary);margin-bottom:8px;", "Шаг {step_index + 1} из {total_steps}" }
                        div { style: "font-weight:600;font-size:16px;margin-bottom:16px;", "{step_title}" }
                        if !error_msg.read().is_empty() {
                            div { style: "color:#ff4757;font-size:12px;margin-bottom:8px;", "{error_msg.read()}" }
                        }
                        match state.read().step {
                            ConciergeStep::ServiceType => rsx! {
                                div { style: "display:flex;gap:8px;flex-wrap:wrap;",
                                    for i in 0..5 {
                                        button {
                                            class: if state.read().service_type == Some(i as u32) { "obj-btn" } else { "obj-btn secondary" },
                                            onclick: move |_| { state.write().service_type = Some(i as u32); },
                                            { if lang == Lang::Russian {
                                                match i as u32 { 0 => "Домашние", 1 => "Бизнес", 2 => "Персональные", 3 => "Технические", 4 => "VIP", _ => "" }
                                            } else {
                                                match i as u32 { 0 => "Home", 1 => "Business", 2 => "Personal", 3 => "Tech", 4 => "VIP", _ => "" }
                                            } }
                                        }
                                    }
                                }
                            },
                            ConciergeStep::Subservice => {
                                let service_type = state.read().service_type.unwrap_or(0);
                                let subs = match service_type {
                                    0 => crate::ui::turbobot_catalog::SUBSERVICES_HOME,
                                    1 => crate::ui::turbobot_catalog::SUBSERVICES_BUSINESS,
                                    2 => crate::ui::turbobot_catalog::SUBSERVICES_PERSONAL,
                                    3 => crate::ui::turbobot_catalog::SUBSERVICES_TECH,
                                    4 => crate::ui::turbobot_catalog::SUBSERVICES_VIP,
                                    _ => crate::ui::turbobot_catalog::SUBSERVICES_HOME,
                                };
                                rsx! {
                                    div { style: "display:flex;gap:8px;flex-wrap:wrap;",
                                        for s in subs.iter() {
                                            button {
                                                class: if state.read().subservice.as_deref() == Some(s.key) { "obj-btn" } else { "obj-btn secondary" },
                                                onclick: move |_| { state.write().subservice = Some(s.key.to_string()); },
                                                { if lang == Lang::Russian { s.name_ru } else { s.name_en } }
                                            }
                                        }
                                    }
                                }
                            }
                            ConciergeStep::Urgency => rsx! {
                                div { style: "display:flex;gap:8px;flex-wrap:wrap;",
                                    for i in 0..5 {
                                        button {
                                            class: if state.read().urgency == Some(i as u32) { "obj-btn" } else { "obj-btn secondary" },
                                            onclick: move |_| { state.write().urgency = Some(i as u32); },
                                            { if lang == Lang::Russian {
                                                match i as u32 { 0 => "Срочно", 1 => "Сегодня", 2 => "Завтра", 3 => "На неделе", 4 => "Гибко", _ => "" }
                                            } else {
                                                match i as u32 { 0 => "Immediate", 1 => "Today", 2 => "Tomorrow", 3 => "This week", 4 => "Flexible", _ => "" }
                                            } }
                                        }
                                    }
                                }
                            },
                            ConciergeStep::Details => rsx! {
                                textarea {
                                    class: "field",
                                    placeholder: if lang == Lang::Russian { "Опишите задачу" } else { "Describe task" },
                                    value: "{state.read().details}",
                                    oninput: move |e: Event<FormData>| { state.write().details = e.value(); },
                                    style: "min-height:90px;resize:vertical;"
                                }
                            },
                            ConciergeStep::Budget => rsx! {
                                div { style: "display:flex;gap:8px;flex-wrap:wrap;",
                                    for i in 0..4 {
                                        button {
                                            class: if state.read().budget == Some(i as u32) { "obj-btn" } else { "obj-btn secondary" },
                                            onclick: move |_| { state.write().budget = Some(i as u32); },
                                            { if lang == Lang::Russian {
                                                match i as u32 { 0 => "Базовый", 1 => "Стандарт", 2 => "Премиум", 3 => "VIP", _ => "" }
                                            } else {
                                                match i as u32 { 0 => "Basic", 1 => "Standard", 2 => "Premium", 3 => "VIP", _ => "" }
                                            } }
                                        }
                                    }
                                }
                            },
                            ConciergeStep::Preferences => rsx! {
                                textarea {
                                    class: "field",
                                    placeholder: if lang == Lang::Russian { "Предпочтения" } else { "Preferences" },
                                    value: "{state.read().preferences}",
                                    oninput: move |e: Event<FormData>| { state.write().preferences = e.value(); },
                                    style: "min-height:70px;resize:vertical;"
                                }
                            },
                            ConciergeStep::Contact => rsx! {
                                input {
                                    class: "field",
                                    placeholder: if lang == Lang::Russian { "Телефон / Telegram" } else { "Phone / Telegram" },
                                    value: "{state.read().contact}",
                                    oninput: move |e: Event<FormData>| { state.write().contact = e.value(); }
                                }
                            },
                            ConciergeStep::Confirmation => rsx! {
                                div { style: "font-size:13px;color:var(--text-secondary);",
                                    if lang == Lang::Russian {
                                        "Проверьте данные перед отправкой. После подтверждения запрос будет создан с ID TURBO-REQ-*"
                                    } else {
                                        "Review data before submit. After confirmation request will be created with ID TURBO-REQ-*"
                                    }
                                }
                            },
                            _ => rsx! {}
                        }
                    }
                    div { style: "display:flex;gap:8px;margin-top:16px;",
                        button {
                            class: "obj-btn secondary",
                            onclick: handle_back,
                            if state.read().step != ConciergeStep::ServiceType {
                                if lang == Lang::Russian { "Назад" } else { "Back" }
                            } else {
                                if lang == Lang::Russian { "Отмена" } else { "Cancel" }
                            }
                        }
                        button {
                            class: "obj-btn",
                            onclick: handle_next,
                            if state.read().step == ConciergeStep::Confirmation {
                                if lang == Lang::Russian { "Отправить" } else { "Submit" }
                            } else {
                                if lang == Lang::Russian { "Далее" } else { "Next" }
                            }
                        }
                    }
                }
                BottomNav {}
            }
        }
    }
}
