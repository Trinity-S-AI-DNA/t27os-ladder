//! Bottom tab bar — five equal slots, line icons, no theme control.
//! The sun/moon switch lives in the screen header so it cannot stretch a tab.

use crate::trios::i18n::{
    t, T_NAV_ABOUT, T_NAV_CALENDAR, T_NAV_MY_BOOKINGS, T_NAV_QUESTS, T_NAV_SECRET,
};
use crate::ui::routes::Route;
use dioxus::prelude::*;

fn icon_house() -> Element {
    rsx! {
        svg { class: "nav-svg", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.6", stroke_linejoin: "round",
            path { d: "M4 10.5 12 4l8 6.5V20a1 1 0 0 1-1 1h-5.2v-6.2H10.2V21H5a1 1 0 0 1-1-1z" }
        }
    }
}
fn icon_bell() -> Element {
    rsx! {
        svg { class: "nav-svg", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.6", stroke_linecap: "round", stroke_linejoin: "round",
            path { d: "M6 16V10a6 6 0 1 1 12 0v6l1.2 2H4.8z" }
            path { d: "M10 18a2 2 0 0 0 4 0" }
        }
    }
}
fn icon_car() -> Element {
    rsx! {
        svg { class: "nav-svg", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.6", stroke_linecap: "round", stroke_linejoin: "round",
            path { d: "M4 15v2h2.2a1.8 1.8 0 0 0 3.6 0h4.4a1.8 1.8 0 0 0 3.6 0H20v-2l-1.6-4.2A2 2 0 0 0 16.5 9H7.5a2 2 0 0 0-1.9 1.4z" }
            path { d: "M7 9l1-3h8l1 3" }
        }
    }
}
fn icon_note() -> Element {
    rsx! {
        svg { class: "nav-svg", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.6", stroke_linecap: "round", stroke_linejoin: "round",
            path { d: "M7 3.5h7.2L19 8.2V20a1 1 0 0 1-1 1H7a1 1 0 0 1-1-1V4.5a1 1 0 0 1 1-1z" }
            path { d: "M14 3.5V8h5" }
            path { d: "M9 13h6M9 16.5h4" }
        }
    }
}
fn icon_user() -> Element {
    rsx! {
        svg { class: "nav-svg", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.6", stroke_linecap: "round",
            circle { cx: "12", cy: "8", r: "3.2" }
            path { d: "M5.5 19.5c1.2-3 3.5-4.5 6.5-4.5s5.3 1.5 6.5 4.5" }
        }
    }
}

#[component]
pub fn BottomNav(#[props(default)] cart_count: u32) -> Element {
    let _ = cart_count;
    let route = use_route::<Route>();
    let lang = crate::ui::lang::current_lang();

    let item = |active: bool, icon: Element, label: &str| -> Element {
        rsx! {
            div { class: if active { "nav-item active" } else { "nav-item" },
                span { class: "nav-icon", {icon} }
                span { class: "nav-label", "{label}" }
            }
        }
    };

    rsx! {
        nav { class: "bottom-nav",
            Link { to: Route::Quests {},
                {item(matches!(route, Route::Quests {}), icon_house(), t(lang, T_NAV_QUESTS)) }
            }
            Link { to: Route::Calendar {},
                {item(matches!(route, Route::Calendar {}), icon_bell(), t(lang, T_NAV_CALENDAR)) }
            }
            Link { to: Route::SecretEvents {},
                {item(matches!(route, Route::SecretEvents {}), icon_car(), t(lang, T_NAV_SECRET)) }
            }
            Link { to: Route::MyBookings {},
                {item(matches!(route, Route::MyBookings {}), icon_user(), t(lang, T_NAV_MY_BOOKINGS)) }
            }
            Link { to: Route::AboutAgency {},
                {item(matches!(route, Route::AboutAgency {}), icon_note(), t(lang, T_NAV_ABOUT)) }
            }
        }
    }
}
