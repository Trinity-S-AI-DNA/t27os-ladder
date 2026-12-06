//! TURBOTBOT catalog domain — compiled source from turbobot_concierge.t27
//! No network, no JSON, no GIVEL. Statically compiled Rust data.

use crate::trios::core::Lang;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ServiceCategory {
    Home = 0,
    Business = 1,
    Personal = 2,
    Tech = 3,
    Vip = 4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Urgency {
    Immediate = 0,
    Today = 1,
    Tomorrow = 2,
    ThisWeek = 3,
    Flexible = 4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tier {
    Basic = 0,
    Standard = 1,
    Premium = 2,
    Vip = 3,
}

#[derive(Debug, Clone)]
pub struct ServiceCategoryMeta {
    pub id: ServiceCategory,
    pub name_ru: &'static str,
    pub name_en: &'static str,
    pub description_ru: &'static str,
    pub description_en: &'static str,
    pub icon: &'static str,
    pub color: &'static str,
}

#[derive(Debug, Clone)]
pub struct SubServiceMeta {
    pub key: &'static str,
    pub name_ru: &'static str,
    pub name_en: &'static str,
    pub description_ru: &'static str,
    pub description_en: &'static str,
}

#[derive(Debug, Clone)]
pub struct PricingEstimate {
    pub multiplier: f64,
    pub min_thb: u32,
    pub max_thb: u32,
}

pub const CATEGORIES: &[ServiceCategoryMeta] = &[
    ServiceCategoryMeta {
        id: ServiceCategory::Home,
        name_ru: "Домашние услуги",
        name_en: "Home services",
        description_ru: "Уборка, стирка, готовка, закупки, транспорт",
        description_en: "Cleaning, laundry, cooking, shopping, transport",
        icon: "🏠",
        color: "#2a9d8f",
    },
    ServiceCategoryMeta {
        id: ServiceCategory::Business,
        name_ru: "Бизнес-услуги",
        name_en: "Business services",
        description_ru: "Офисы, мероприятия, поставки, управление объектами",
        description_en: "Offices, events, supply chain, facility management",
        icon: "💼",
        color: "#264653",
    },
    ServiceCategoryMeta {
        id: ServiceCategory::Personal,
        name_ru: "Персональные услуги",
        name_en: "Personal services",
        description_ru: "Ассистент, поручения, питомцы, путешествия, wellness",
        description_en: "Assistant, errands, pet care, travel, wellness",
        icon: "🧑‍💼",
        color: "#e9c46a",
    },
    ServiceCategoryMeta {
        id: ServiceCategory::Tech,
        name_ru: "Технические услуги",
        name_en: "Tech services",
        description_ru: "Умный дом, IT-поддержка, ремонт, безопасность",
        description_en: "Smart home, IT support, appliance repair, security",
        icon: "🛠️",
        color: "#f4a261",
    },
    ServiceCategoryMeta {
        id: ServiceCategory::Vip,
        name_ru: "VIP-услуги",
        name_en: "VIP services",
        description_ru: "Дворецкий, менеджер образа жизни, экстренная помощь",
        description_en: "Butler, lifestyle manager, emergency response",
        icon: "👑",
        color: "#d62828",
    },
];

pub const SUBSERVICES_HOME: &[SubServiceMeta] = &[
    SubServiceMeta {
        key: "cleaning",
        name_ru: "Глубокая уборка",
        name_en: "Deep cleaning",
        description_ru: "Полная уборка помещений",
        description_en: "Full premises cleaning",
    },
    SubServiceMeta {
        key: "laundry",
        name_ru: "Стирка и глажка",
        name_en: "Laundry & ironing",
        description_ru: "Стирка и глажка белья",
        description_en: "Laundry and ironing",
    },
    SubServiceMeta {
        key: "cooking",
        name_ru: "Приготовление еды",
        name_en: "Cooking",
        description_ru: "Приготовление блюд",
        description_en: "Meal preparation",
    },
    SubServiceMeta {
        key: "shopping",
        name_ru: "Продовольственные закупки",
        name_en: "Grocery shopping",
        description_ru: "Закупка продуктов",
        description_en: "Food procurement",
    },
    SubServiceMeta {
        key: "delivery",
        name_ru: "Доставка товаров",
        name_en: "Delivery",
        description_ru: "Доставка по городу",
        description_en: "City delivery",
    },
    SubServiceMeta {
        key: "maintenance",
        name_ru: "Техническое обслуживание",
        name_en: "Maintenance",
        description_ru: "Обслуживание дома",
        description_en: "Home maintenance",
    },
    SubServiceMeta {
        key: "transport",
        name_ru: "Транспортные услуги",
        name_en: "Transport services",
        description_ru: "Персональный водитель",
        description_en: "Personal driver",
    },
];

pub const SUBSERVICES_BUSINESS: &[SubServiceMeta] = &[
    SubServiceMeta {
        key: "office_clean",
        name_ru: "Уборка офисов",
        name_en: "Office cleaning",
        description_ru: "Чистота офиса",
        description_en: "Office cleanliness",
    },
    SubServiceMeta {
        key: "event_support",
        name_ru: "Поддержка мероприятий",
        name_en: "Event support",
        description_ru: "Организация мероприятий",
        description_en: "Event organization",
    },
    SubServiceMeta {
        key: "supply_chain",
        name_ru: "Управление поставками",
        name_en: "Supply chain",
        description_ru: "Поставки и логистика",
        description_en: "Supplies and logistics",
    },
    SubServiceMeta {
        key: "facility_mgt",
        name_ru: "Управление объектами",
        name_en: "Facility management",
        description_ru: "Управление недвижимостью",
        description_en: "Property management",
    },
    SubServiceMeta {
        key: "concierge",
        name_ru: "Консьерж-услуги",
        name_en: "Concierge",
        description_ru: "Консьерж для бизнеса",
        description_en: "Business concierge",
    },
];

pub const SUBSERVICES_PERSONAL: &[SubServiceMeta] = &[
    SubServiceMeta {
        key: "personal_assistant",
        name_ru: "Личный ассистент",
        name_en: "Personal assistant",
        description_ru: "Помощь в делах",
        description_en: "Help with tasks",
    },
    SubServiceMeta {
        key: "errands",
        name_ru: "Разовые поручения",
        name_en: "Errands",
        description_ru: "Бытовые поручения",
        description_en: "Household errands",
    },
    SubServiceMeta {
        key: "pet_care",
        name_ru: "Забота о питомцах",
        name_en: "Pet care",
        description_ru: "Уход за животными",
        description_en: "Animal care",
    },
    SubServiceMeta {
        key: "travel",
        name_ru: "Организация путешествий",
        name_en: "Travel",
        description_ru: "Путешествия под ключ",
        description_en: "Travel planning",
    },
    SubServiceMeta {
        key: "wellness",
        name_ru: "Уход за собой",
        name_en: "Wellness",
        description_ru: "SPA и здоровье",
        description_en: "SPA and health",
    },
    SubServiceMeta {
        key: "social",
        name_ru: "Организация встреч",
        name_en: "Social planning",
        description_ru: "Встречи и мероприятия",
        description_en: "Meetings and events",
    },
];

pub const SUBSERVICES_TECH: &[SubServiceMeta] = &[
    SubServiceMeta {
        key: "smart_home",
        name_ru: "Умный дом",
        name_en: "Smart home",
        description_ru: "Автоматизация дома",
        description_en: "Home automation",
    },
    SubServiceMeta {
        key: "it_support",
        name_ru: "IT поддержка",
        name_en: "IT support",
        description_ru: "Помощь с техникой",
        description_en: "Tech help",
    },
    SubServiceMeta {
        key: "appliance_repair",
        name_ru: "Ремонт техники",
        name_en: "Appliance repair",
        description_ru: "Ремонт устройств",
        description_en: "Device repair",
    },
    SubServiceMeta {
        key: "security",
        name_ru: "Системы безопасности",
        name_en: "Security",
        description_ru: "Охрана и контроль",
        description_en: "Security and control",
    },
];

pub const SUBSERVICES_VIP: &[SubServiceMeta] = &[
    SubServiceMeta {
        key: "butler",
        name_ru: "Дворецкий",
        name_en: "Butler",
        description_ru: "Личный дворецкий",
        description_en: "Personal butler",
    },
    SubServiceMeta {
        key: "lifestyle_mgr",
        name_ru: "Менеджер образа жизни",
        name_en: "Lifestyle manager",
        description_ru: "Управление образом жизни",
        description_en: "Lifestyle management",
    },
    SubServiceMeta {
        key: "emergency_resp",
        name_ru: "Экстренная помощь",
        name_en: "Emergency response",
        description_ru: "Круглосуточная помощь",
        description_en: "24/7 assistance",
    },
];

pub fn category_meta(cat: ServiceCategory) -> &'static ServiceCategoryMeta {
    for m in CATEGORIES {
        if m.id == cat {
            return m;
        }
    }
    &CATEGORIES[0]
}

pub fn subservices_for(cat: ServiceCategory) -> &'static [SubServiceMeta] {
    match cat {
        ServiceCategory::Home => SUBSERVICES_HOME,
        ServiceCategory::Business => SUBSERVICES_BUSINESS,
        ServiceCategory::Personal => SUBSERVICES_PERSONAL,
        ServiceCategory::Tech => SUBSERVICES_TECH,
        ServiceCategory::Vip => SUBSERVICES_VIP,
    }
}

pub fn service_name(cat: ServiceCategory, lang: Lang) -> &'static str {
    let m = category_meta(cat);
    if lang == Lang::Russian {
        m.name_ru
    } else {
        m.name_en
    }
}

pub fn subservice_name(key: &str, lang: Lang) -> &'static str {
    let all = [
        SUBSERVICES_HOME,
        SUBSERVICES_BUSINESS,
        SUBSERVICES_PERSONAL,
        SUBSERVICES_TECH,
        SUBSERVICES_VIP,
    ];
    for list in all {
        for s in list {
            if s.key == key {
                return if lang == Lang::Russian {
                    s.name_ru
                } else {
                    s.name_en
                };
            }
        }
    }
    ""
}

pub fn urgency_name(u: Urgency, lang: Lang) -> &'static str {
    match u {
        Urgency::Immediate => {
            if lang == Lang::Russian {
                "Срочно"
            } else {
                "Immediate"
            }
        }
        Urgency::Today => {
            if lang == Lang::Russian {
                "Сегодня"
            } else {
                "Today"
            }
        }
        Urgency::Tomorrow => {
            if lang == Lang::Russian {
                "Завтра"
            } else {
                "Tomorrow"
            }
        }
        Urgency::ThisWeek => {
            if lang == Lang::Russian {
                "На неделе"
            } else {
                "This week"
            }
        }
        Urgency::Flexible => {
            if lang == Lang::Russian {
                "Гибко"
            } else {
                "Flexible"
            }
        }
    }
}

pub fn tier_name(t: Tier, lang: Lang) -> &'static str {
    match t {
        Tier::Basic => {
            if lang == Lang::Russian {
                "Базовый"
            } else {
                "Basic"
            }
        }
        Tier::Standard => {
            if lang == Lang::Russian {
                "Стандарт"
            } else {
                "Standard"
            }
        }
        Tier::Premium => {
            if lang == Lang::Russian {
                "Премиум"
            } else {
                "Premium"
            }
        }
        Tier::Vip => {
            if lang == Lang::Russian {
                "VIP"
            } else {
                "VIP"
            }
        }
    }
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

pub fn estimate_range(multiplier: f64) -> PricingEstimate {
    let base_min = 500u32;
    let base_max = 2000u32;
    let min = ((base_min as f64) * multiplier) as u32;
    let max = ((base_max as f64) * multiplier) as u32;
    PricingEstimate {
        multiplier,
        min_thb: min,
        max_thb: max,
    }
}
