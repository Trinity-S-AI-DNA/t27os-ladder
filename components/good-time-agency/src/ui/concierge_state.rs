use chrono::{Datelike, Local};
use dioxus::prelude::*;
use web_sys::Storage;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ConciergeStep {
    ServiceType = 0,
    Subservice = 1,
    Urgency = 2,
    Details = 3,
    Budget = 4,
    Preferences = 5,
    Contact = 6,
    Confirmation = 7,
    Done = 8,
}

#[derive(Clone, Debug)]
pub struct ConciergeState {
    pub step: ConciergeStep,
    pub service_type: Option<u32>,
    pub subservice: Option<String>,
    pub urgency: Option<u32>,
    pub details: String,
    pub budget: Option<u32>,
    pub preferences: String,
    pub contact: String,
    pub errors: Vec<String>,
    pub request_context: Option<RequestContext>,
}

impl Default for ConciergeState {
    fn default() -> Self {
        Self {
            step: ConciergeStep::ServiceType,
            service_type: None,
            subservice: None,
            urgency: None,
            details: String::new(),
            budget: None,
            preferences: String::new(),
            contact: String::new(),
            errors: Vec::new(),
            request_context: None,
        }
    }
}

pub fn next_step(current: ConciergeStep) -> ConciergeStep {
    match current {
        ConciergeStep::ServiceType => ConciergeStep::Subservice,
        ConciergeStep::Subservice => ConciergeStep::Urgency,
        ConciergeStep::Urgency => ConciergeStep::Details,
        ConciergeStep::Details => ConciergeStep::Budget,
        ConciergeStep::Budget => ConciergeStep::Preferences,
        ConciergeStep::Preferences => ConciergeStep::Contact,
        ConciergeStep::Contact => ConciergeStep::Confirmation,
        ConciergeStep::Confirmation => ConciergeStep::Done,
        ConciergeStep::Done => ConciergeStep::Done,
    }
}

pub fn step_valid(state: &ConciergeState, step: ConciergeStep) -> bool {
    match step {
        ConciergeStep::ServiceType => state.service_type.is_some(),
        ConciergeStep::Subservice => state.subservice.as_ref().map_or(false, |s| !s.is_empty()),
        ConciergeStep::Urgency => state.urgency.is_some(),
        ConciergeStep::Details => !state.details.trim().is_empty(),
        ConciergeStep::Budget => state.budget.is_some(),
        ConciergeStep::Preferences => true,
        ConciergeStep::Contact => !state.contact.trim().is_empty(),
        ConciergeStep::Confirmation => true,
        ConciergeStep::Done => true,
    }
}

pub fn generate_request_id(surface: &str, seq: u32) -> String {
    let now = Local::now();
    let yymmdd = format!("{:02}{:02}{:02}", now.year() % 100, now.month(), now.day());
    format!("TURBO-REQ-{}-{}-{seq:04}", yymmdd, surface)
}

pub fn pricing_multiplier(service_type: u32, urgency: u32, tier: u32) -> f64 {
    let mut base = 1.0;
    if service_type == 4 {
        base *= 2.5;
    } else if service_type == 1 {
        base *= 1.8;
    } else if service_type == 3 {
        base *= 1.5;
    } else if service_type == 2 {
        base *= 1.2;
    }

    if urgency == 0 {
        base *= 2.0;
    } else if urgency == 1 {
        base *= 1.5;
    } else if urgency == 2 {
        base *= 1.2;
    }

    if tier == 3 {
        base *= 3.0;
    } else if tier == 2 {
        base *= 2.0;
    } else if tier == 1 {
        base *= 1.5;
    }

    base
}

pub const SERVICE_NAMES_RU: [&str; 5] = [
    "Домашние услуги",
    "Бизнес-услуги",
    "Персональные услуги",
    "Технические услуги",
    "VIP-услуги",
];
pub const URGENCY_LABELS_RU: [&str; 5] =
    ["immediate", "today", "tomorrow", "this_week", "flexible"];
pub const BUDGET_LABELS_RU: [&str; 4] = ["basic", "standard", "premium", "vip"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestSurface {
    Web,
    Vps,
    Mac,
    Site,
    TgGrp,
}

impl RequestSurface {
    pub fn as_str(&self) -> &'static str {
        match self {
            RequestSurface::Web => "WEB",
            RequestSurface::Vps => "VPS",
            RequestSurface::Mac => "MAC",
            RequestSurface::Site => "SITE",
            RequestSurface::TgGrp => "GRP",
        }
    }
}

#[derive(Debug, Clone)]
pub struct RequestContext {
    pub surface: RequestSurface,
    pub seq: u32,
}

pub fn get_session_seq() -> u32 {
    use wasm_bindgen::JsCast;
    let window = web_sys::window().unwrap();
    if let Ok(Some(storage)) = window.session_storage() {
        if let Ok(Some(val)) = storage.get_item("turbo_seq") {
            if let Ok(num) = val.parse::<u32>() {
                let next = num + 1;
                let _ = storage.set_item("turbo_seq", &next.to_string());
                return next;
            }
        }
    }
    1
}

pub fn generate_request_id_ctx(ctx: &RequestContext) -> String {
    let now = Local::now();
    let yymmdd = format!("{:02}{:02}{:02}", now.year() % 100, now.month(), now.day());
    format!(
        "TURBO-REQ-{}-{}-{:04}",
        yymmdd,
        ctx.surface.as_str(),
        ctx.seq
    )
}
