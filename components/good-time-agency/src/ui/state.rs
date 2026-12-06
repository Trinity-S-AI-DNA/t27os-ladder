// Global State Management with Dioxus Signals
use crate::ui::api::types::ServerCartItem;
use crate::ui::theme::Theme;
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CartItemType {
    Strain,
    Accessory,
    Tea,
    Set,
}

/// Shopping cart item
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CartItem {
    pub id: String,
    pub name: String,
    pub price: f64,
    pub quantity: u32,
    pub image_url: Option<String>,
    pub item_type: CartItemType,
    /// A3: per-drink fulfillment — Some("dine_in") / Some("takeaway") for drinks,
    /// None for everything else. Chosen via a toggle on drink cart lines.
    #[serde(default)]
    pub fulfillment: Option<String>,
}

impl CartItem {
    /// Loop #11/15: convert a server-side cart line to the local UI model.
    /// Shared helper so app.rs and cart_screen.rs do not drift.
    pub fn from_server(item: ServerCartItem) -> Option<Self> {
        let item_type = match item.kind.as_str() {
            "strain" => CartItemType::Strain,
            "accessory" => CartItemType::Accessory,
            "tea" => CartItemType::Tea,
            "set" => CartItemType::Set,
            _ => return None,
        };
        let quantity = item.quantity.max(0) as u32;
        if quantity == 0 {
            return None;
        }
        Some(Self {
            id: item.catalog_id,
            name: item.name,
            price: if item.unit_price.is_finite() {
                item.unit_price.max(0.0)
            } else {
                0.0
            },
            quantity,
            image_url: item.image_url,
            item_type,
            fulfillment: None,
        })
    }
}

/// Shopping cart
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cart {
    pub items: Vec<CartItem>,
    pub total: f64,
}

impl Cart {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            total: 0.0,
        }
    }

    pub fn add_item(&mut self, item: CartItem) {
        if let Some(existing) = self.items.iter_mut().find(|i| i.id == item.id) {
            existing.quantity = existing.quantity.saturating_add(item.quantity);
        } else {
            self.items.push(item);
        }
        self.recalculate_total();
    }

    pub fn remove_item(&mut self, id: &str) {
        self.items.retain(|i| i.id != id);
        self.recalculate_total();
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.total = 0.0;
    }

    pub fn recalculate_total(&mut self) {
        self.total = self
            .items
            .iter()
            .map(|i| {
                let price = if i.price.is_finite() {
                    i.price.max(0.0)
                } else {
                    0.0
                };
                price * i.quantity as f64
            })
            .sum();
    }
}

impl Default for Cart {
    fn default() -> Self {
        Self::new()
    }
}

/// Hook to access cart state
pub fn use_cart_state() -> Signal<Cart> {
    use_context::<Signal<Cart>>()
}

/// Provider component for cart state
#[component]
pub fn CartStateProvider(children: Element) -> Element {
    let cart = use_memo(Cart::new);
    provide_context(cart);
    rsx! {
        { children }
    }
}

/// Theme preference — persisted in localStorage.
pub fn use_theme_state() -> Signal<Theme> {
    use_context::<Signal<Theme>>()
}

/// Provider component for theme state.
///
/// The boot script in index.html already applied the effective theme
/// (explicit localStorage choice > Telegram colorScheme > OS preference >
/// dark) to the data-theme attribute; this provider adopts that value on
/// mount (wasm32), defaults to Dark, and writes back on every change — but
/// only when the choice is explicit (wwb_theme_explicit marker), so auto
/// changes never freeze auto-theme. Also updates the data-theme attribute on
/// the html element so CSS variables switch immediately.
#[component]
pub fn ThemeStateProvider(children: Element) -> Element {
    let mut theme = use_signal(|| {
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(window) = web_sys::window() {
                // The boot script in index.html already applied the effective
                // theme (explicit localStorage choice > Telegram colorScheme >
                // OS preference > dark) to the data-theme attribute. Adopt that
                // value so the wasm signal matches what the user sees.
                if let Some(html) = window.document().and_then(|d| d.document_element()) {
                    if let Some(attr) = html.get_attribute("data-theme") {
                        if attr == "light" {
                            return Theme::Light;
                        }
                    }
                }
            }
        }
        Theme::Dark
    });

    // Persist theme changes to localStorage and sync the html attribute.
    use_effect(move || {
        let t = theme.read();
        let attr = t.as_str();
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(window) = web_sys::window() {
                if let Ok(Some(storage)) = window.local_storage() {
                    // Only an explicit user choice is persisted as the saved
                    // theme. Auto changes (Telegram colorScheme / OS) are
                    // applied live but must NOT become a stored choice, or
                    // the boot script would treat them as explicit and stop
                    // following Telegram.
                    let explicit = matches!(
                        storage.get_item("wwb_theme_explicit"),
                        Ok(Some(ref v)) if v == "1"
                    );
                    if explicit {
                        let _ = storage.set_item("wwb_theme", attr);
                    }
                }
                if let Some(html) = window.document().and_then(|d| d.document_element()) {
                    let _ = html.set_attribute("data-theme", attr);
                }
                let bg = if attr == "dark" { "#000000" } else { "#ffffff" };
                let _ = document::eval(&format!(
                    r#"if(window.Telegram&&window.Telegram.WebApp){{try{{window.Telegram.WebApp.setBackgroundColor("{bg}");}}catch(e){{}}try{{window.Telegram.WebApp.setHeaderColor("{bg}");}}catch(e){{}}}}"#
                ));
            }
        }
    });

    // Auto-theme mirror: the boot script re-resolves the effective theme when
    // Telegram fires themeChanged (or the OS preference flips) and dispatches
    // the `wwb-theme` event. Mirror that into the wasm signal so the 🌓 toggle
    // stays in sync with what the user sees.
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        let mut theme_mirror = theme;
        let handler =
            wasm_bindgen::closure::Closure::wrap(Box::new(move |_event: web_sys::Event| {
                if let Some(window) = web_sys::window() {
                    if let Some(html) = window.document().and_then(|d| d.document_element()) {
                        if let Some(attr) = html.get_attribute("data-theme") {
                            let next = if attr == "light" {
                                Theme::Light
                            } else {
                                Theme::Dark
                            };
                            theme_mirror.set(next);
                        }
                    }
                }
            }) as Box<dyn FnMut(web_sys::Event)>);
        if let Some(window) = web_sys::window() {
            let registered = window
                .add_event_listener_with_callback("wwb-theme", handler.as_ref().unchecked_ref())
                .is_ok();
            if registered {
                // One listener per app lifetime; it intentionally never drops.
                handler.forget();
            }
        }
    }

    provide_context(theme);

    rsx! {
        { children }
    }
}

/// Current route signal (shared across app)
#[component]
pub fn RouteProvider(children: Element) -> Element {
    let route = use_memo(|| "/".to_string());
    provide_context(route);
    rsx! {
        { children }
    }
}

/// Set the current route (navigate)
pub fn set_route(route: &str) {
    if let Some(mut signal) = try_use_context::<Signal<String>>() {
        *signal.write() = route.to_string();
    }
}

/// Hook to get current route
pub fn use_current_route() -> Signal<String> {
    use_context::<Signal<String>>()
}
