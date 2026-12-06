//! TURBOTBOT — каталог услуг
//! Источник — turbobot_catalog. Локальные кадры по категориям.

use crate::trios::core::Lang;
use crate::trios::i18n::{t, T_CATALOG, T_TURBOTBOT_CATALOG_SUBTITLE, T_TURBOTBOT_REQUEST_SERVICE};
use crate::ui::components::bottom_nav::BottomNav;
use crate::ui::lang::current_lang;
use crate::ui::routes::Route;
use crate::ui::theme::BrandBar;
use crate::ui::turbobot_catalog::{
    category_meta, service_name, ServiceCategory, ServiceCategoryMeta,
};
use dioxus::prelude::*;

#[component]
fn CategoryCard(cat: ServiceCategory) -> Element {
    let lang = current_lang();
    let nav = navigator();
    let meta = category_meta(cat);
    let title = service_name(cat, lang);
    let desc = localized_meta(meta, lang);
    let img_src = match cat {
        ServiceCategory::Home => "/assets/image-1773064518926-497612320.webp",
        ServiceCategory::Business => "/assets/image-1773065226389-947899309.webp",
        ServiceCategory::Personal => "/assets/image-1773065079896-792874300.webp",
        ServiceCategory::Tech => "/assets/image-1773047244710-124668491.webp",
        ServiceCategory::Vip => "/assets/image-1773048170114-367902368.webp",
    };

    rsx! {
        div {
            class: "obj-card",
            style: "background:var(--card);border:1px solid var(--border);border-radius:12px;overflow:hidden;display:flex;flex-direction:column;cursor:pointer;box-shadow:0 8px 24px rgba(28,33,39,0.06);",
            onclick: move |_| { nav.push(Route::Application {}); },
            div {
                style: "width:100%;height:150px;overflow:hidden;background:var(--bg2);",
                img {
                    src: "{img_src}",
                    alt: "{title}",
                    style: "width:100%;height:100%;object-fit:cover;",
                }
            }
            div {
                style: "flex:1;padding:12px 12px 0;",
                div { style: "font-size:15px;font-weight:700;color:var(--text);margin-bottom:4px;", "{title}" }
                div { style: "font-size:12px;color:var(--text2);line-height:1.4;", "{desc}" }
            }
            button { class: "obj-btn", style: "margin-top:8px;", "{t(lang, T_TURBOTBOT_REQUEST_SERVICE)}" }
        }
    }
}

fn localized_meta(
    meta: &crate::ui::turbobot_catalog::ServiceCategoryMeta,
    lang: Lang,
) -> &'static str {
    if lang == Lang::Russian {
        meta.description_ru
    } else {
        meta.description_en
    }
}

#[component]
pub fn CatalogScreen() -> Element {
    let lang = current_lang();
    let title = t(lang, T_CATALOG);
    let subtitle = t(lang, T_TURBOTBOT_CATALOG_SUBTITLE);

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
                class: "catalog-grid",
                style: "display:grid;grid-template-columns:1fr 1fr;gap:12px;padding:0 12px;",
                for cat in [
                    ServiceCategory::Home,
                    ServiceCategory::Business,
                    ServiceCategory::Personal,
                    ServiceCategory::Tech,
                    ServiceCategory::Vip,
                ] {
                    CategoryCard { cat }
                }
            }
            BottomNav {}
        }
    }
}
