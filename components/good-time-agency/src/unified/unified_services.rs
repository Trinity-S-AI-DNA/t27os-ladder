use std::sync::Arc;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::{Serialize, Deserialize};

use crate::unified::unified_state::{WoodyUser, Product, ServiceProvider, Brand, Category};

/// Типы сервисов
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub enum ServiceType {
    /// Курьерские услуги
    Courier,
    /// Рестораны и доставка еды
    Restaurant,
    /// Такси и каршеринг
    Taxi,
    /// Услуги по дому
    HomeServices,
    /// Развлечения и мероприятия
    Entertainment,
    /// Медицинские услуги
    Medical,
    /// Образовательные услуги
    Education,
    /// Бизнес услуги
    Business,
    /// Другие услуги
    Other,
}

/// Статус заказа
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub enum OrderStatus {
    /// Новый заказ
    New,
    /// В обработке
    Processing,
    /// Исполнитель найден
    ProviderAssigned,
    /// В работе
    InProgress,
    /// Завершен
    Completed,
    /// Отменен
    Cancelled,
    /// Ошибка
    Error,
}

/// Объединенный заказ
#[derive(Clone, Serialize, Deserialize)]
pub struct UnifiedOrder {
    pub id: Uuid,
    pub user_id: Uuid,
    pub service_type: ServiceType,
    pub status: OrderStatus,
    pub description: String,
    pub price: f64,
    pub currency: String,
    pub provider_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub metadata: serde_json::Value,
    pub rating: Option<f64>,
    pub feedback: Option<String>,
}

/// Данные для создания заказа
#[derive(Serialize, Deserialize)]
pub struct CreateOrderRequest {
    pub service_type: ServiceType,
    pub description: String,
    pub price: f64,
    pub metadata: Option<serde_json::Value>,
}

/// Данные для обновления заказа
#[derive(Serialize, Deserialize)]
pub struct UpdateOrderRequest {
    pub status: Option<OrderStatus>,
    pub provider_id: Option<Uuid>,
    pub rating: Option<f64>,
    pub feedback: Option<String>,
}

/// Пользовательский сервис
#[derive(Clone, Serialize, Deserialize)]
pub struct UserOrder {
    pub id: Uuid,
    pub user: WoodyUser,
    pub order: UnifiedOrder,
    pub provider_name: Option<String>,
    pub provider_rating: Option<f64>,
}

/// Список заказов пользователя
#[derive(Serialize, Deserialize)]
pub struct UserOrdersList {
    pub orders: Vec<UserOrder>,
    pub total_count: i32,
    pub total_pages: i32,
    pub current_page: i32,
}

/// Статистика сервиса
#[derive(Clone, Serialize, Deserialize)]
pub struct ServiceStats {
    pub service_type: ServiceType,
    pub total_orders: i32,
    pub completed_orders: i32,
    pub average_rating: f64,
    pub total_revenue: f64,
    pub average_completion_time: f64,
}

/// Реализация методов для UnifiedOrder
impl UnifiedOrder {
    pub fn new(
        user_id: Uuid,
        service_type: ServiceType,
        description: String,
        price: f64,
        metadata: Option<serde_json::Value>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            user_id,
            service_type,
            status: OrderStatus::New,
            description,
            price,
            currency: "RUB".to_string(),
            provider_id: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            completed_at: None,
            metadata: metadata.unwrap_or(serde_json::json!({})),
            rating: None,
            feedback: None,
        }
    }
    
    pub fn update_status(&mut self, new_status: OrderStatus) {
        self.status = new_status;
        self.updated_at = Utc::now();
        
        if new_status == OrderStatus::Completed {
            self.completed_at = Some(Utc::now());
        }
    }
    
    pub fn assign_provider(&mut self, provider_id: Uuid) {
        self.provider_id = Some(provider_id);
        self.update_status(OrderStatus::ProviderAssigned);
    }
    
    pub fn set_rating(&mut self, rating: f64) {
        self.rating = Some(rating);
        self.updated_at = Utc::now();
    }
    
    pub fn set_feedback(&mut self, feedback: String) {
        self.feedback = Some(feedback);
        self.updated_at = Utc::now();
    }
}

/// Реализация методов для ServiceType
impl ServiceType {
    pub fn to_string(&self) -> String {
        match self {
            ServiceType::Courier => "Курьерские услуги".to_string(),
            ServiceType::Restaurant => "Рестораны и доставка еды".to_string(),
            ServiceType::Taxi => "Такси и каршеринг".to_string(),
            ServiceType::HomeServices => "Услуги по дому".to_string(),
            ServiceType::Entertainment => "Развлечения и мероприятия".to_string(),
            ServiceType::Medical => "Медицинские услуги".to_string(),
            ServiceType::Education => "Образовательные услуги".to_string(),
            ServiceType::Business => "Бизнес услуги".to_string(),
            ServiceType::Other => "Другие услуги".to_string(),
        }
    }
    
    pub fn from_string(s: &str) -> Option<Self> {
        match s {
            "Курьерские услуги" => Some(ServiceType::Courier),
            "Рестораны и доставка еды" => Some(ServiceType::Restaurant),
            "Такси и каршеринг" => Some(ServiceType::Taxi),
            "Услуги по дому" => Some(ServiceType::HomeServices),
            "Развлечения и мероприятия" => Some(ServiceType::Entertainment),
            "Медицинские услуги" => Some(ServiceType::Medical),
            "Образовательные услуги" => Some(ServiceType::Education),
            "Бизнес услуги" => Some(ServiceType::Business),
            "Другие услуги" => Some(ServiceType::Other),
            _ => None,
        }
    }
    
    pub fn get_icon(&self) -> String {
        match self {
            ServiceType::Courier => "🚚".to_string(),
            ServiceType::Restaurant => "🍕".to_string(),
            ServiceType::Taxi => "🚕".to_string(),
            ServiceType::HomeServices => "🏠".to_string(),
            ServiceType::Entertainment => "🎭".to_string(),
            ServiceType::Medical => "🏥".to_string(),
            ServiceType::Education => "📚".to_string(),
            ServiceType::Business => "💼".to_string(),
            ServiceType::Other => "🔧".to_string(),
        }
    }
}

/// Реализация методов для OrderStatus
impl OrderStatus {
    pub fn to_string(&self) -> String {
        match self {
            OrderStatus::New => "Новый",
            OrderStatus::Processing => "В обработке",
            OrderStatus::ProviderAssigned => "Исполнитель найден",
            OrderStatus::InProgress => "В работе",
            OrderStatus::Completed => "Завершен",
            OrderStatus::Cancelled => "Отменен",
            OrderStatus::Error => "Ошибка",
        }
    }
    
    pub fn from_string(s: &str) -> Option<Self> {
        match s {
            "Новый" => Some(OrderStatus::New),
            "В обработке" => Some(OrderStatus::Processing),
            "Исполнитель найден" => Some(OrderStatus::ProviderAssigned),
            "В работе" => Some(OrderStatus::InProgress),
            "Завершен" => Some(OrderStatus::Completed),
            "Отменен" => Some(OrderStatus::Cancelled),
            "Ошибка" => Some(OrderStatus::Error),
            _ => None,
        }
    }
}

/// Сервис для управления заказами
pub struct OrderService {
    pub orders: Vec<UnifiedOrder>,
}

impl OrderService {
    pub fn new() -> Self {
        Self {
            orders: Vec::new(),
        }
    }
    
    pub fn create_order(
        &mut self,
        user_id: Uuid,
        service_type: ServiceType,
        description: String,
        price: f64,
        metadata: Option<serde_json::Value>,
    ) -> UnifiedOrder {
        let order = UnifiedOrder::new(user_id, service_type, description, price, metadata);
        self.orders.push(order.clone());
        order
    }
    
    pub fn get_order(&self, order_id: Uuid) -> Option<&UnifiedOrder> {
        self.orders.iter().find(|o| o.id == order_id)
    }
    
    pub fn get_order_mut(&mut self, order_id: Uuid) -> Option<&mut UnifiedOrder> {
        self.orders.iter_mut().find(|o| o.id == order_id)
    }
    
    pub fn get_user_orders(&self, user_id: Uuid) -> Vec<&UnifiedOrder> {
        self.orders.iter().filter(|o| o.user_id == user_id).collect()
    }
    
    pub fn update_order_status(&mut self, order_id: Uuid, status: OrderStatus) -> bool {
        if let Some(order) = self.get_order_mut(order_id) {
            order.update_status(status);
            true
        } else {
            false
        }
    }
    
    pub fn assign_provider_to_order(&mut self, order_id: Uuid, provider_id: Uuid) -> bool {
        if let Some(order) = self.get_order_mut(order_id) {
            order.assign_provider(provider_id);
            true
        } else {
            false
        }
    }
    
    pub fn set_order_rating(&mut self, order_id: Uuid, rating: f64) -> bool {
        if let Some(order) = self.get_order_mut(order_id) {
            order.set_rating(rating);
            true
        } else {
            false
        }
    }
    
    pub fn set_order_feedback(&mut self, order_id: Uuid, feedback: String) -> bool {
        if let Some(order) = self.get_order_mut(order_id) {
            order.set_feedback(feedback);
            true
        } else {
            false
        }
    }
    
    pub fn cancel_order(&mut self, order_id: Uuid) -> bool {
        if let Some(order) = self.get_order_mut(order_id) {
            order.update_status(OrderStatus::Cancelled);
            true
        } else {
            false
        }
    }
    
    pub fn get_orders_by_status(&self, status: OrderStatus) -> Vec<&UnifiedOrder> {
        self.orders.iter().filter(|o| o.status == status).collect()
    }
    
    pub fn get_orders_by_service_type(&self, service_type: ServiceType) -> Vec<&UnifiedOrder> {
        self.orders.iter().filter(|o| o.service_type == service_type).collect()
    }
    
    pub fn get_service_stats(&self, service_type: ServiceType) -> ServiceStats {
        let service_orders = self.get_orders_by_service_type(service_type);
        let total_orders = service_orders.len() as i32;
        let completed_orders = service_orders
            .iter()
            .filter(|o| o.status == OrderStatus::Completed)
            .count() as i32;
        let total_revenue: f64 = service_orders
            .iter()
            .filter(|o| o.status == OrderStatus::Completed)
            .map(|o| o.price)
            .sum();
        let average_rating = service_orders
            .iter()
            .filter(|o| o.rating.is_some())
            .map(|o| o.rating.unwrap())
            .sum::<f64>() / service_orders
            .iter()
            .filter(|o| o.rating.is_some())
            .count() as f64;
        
        ServiceStats {
            service_type,
            total_orders,
            completed_orders,
            average_rating: if average_rating.is_finite() { average_rating } else { 0.0 },
            total_revenue,
            average_completion_time: 0.0, // TODO: Implement completion time tracking
        }
    }
}

/// Сервис для управления пользователями
pub struct UserService {
    pub users: Vec<WoodyUser>,
}

impl UserService {
    pub fn new() -> Self {
        Self {
            users: Vec::new(),
        }
    }
    
    pub fn create_user(
        &mut self,
        name: String,
        telegram_id: Option<i64>,
        email: Option<String>,
        phone: Option<String>,
    ) -> WoodyUser {
        let user = WoodyUser {
            id: Uuid::new_v4(),
            telegram_id,
            name,
            email,
            phone,
            reputation: 0.0,
            stars: 0,
            level: 1,
            garden: crate::unified::unified_state::Garden::new(),
        };
        self.users.push(user.clone());
        user
    }
    
    pub fn get_user(&self, user_id: Uuid) -> Option<&WoodyUser> {
        self.users.iter().find(|u| u.id == user_id)
    }
    
    pub fn get_user_by_telegram_id(&self, telegram_id: i64) -> Option<&WoodyUser> {
        self.users.iter().find(|u| u.telegram_id == Some(telegram_id))
    }
    
    pub fn update_user_reputation(&mut self, user_id: Uuid, reputation: f64) -> bool {
        if let Some(user) = self.users.iter_mut().find(|u| u.id == user_id) {
            user.reputation = reputation;
            true
        } else {
            false
        }
    }
}

/// Сервис для управления исполнителями
pub struct ProviderService {
    pub providers: Vec<ServiceProvider>,
}

impl ProviderService {
    pub fn new() -> Self {
        Self {
            providers: Vec::new(),
        }
    }
    
    pub fn create_provider(
        &mut self,
        user_id: Uuid,
        service_types: Vec<ServiceType>,
        specialties: Vec<String>,
    ) -> ServiceProvider {
        let provider = ServiceProvider {
            id: Uuid::new_v4(),
            user_id,
            service_types,
            specialties,
            rating: 0.0,
            availability: crate::unified::unified_state::AvailabilitySchedule::new(),
        };
        self.providers.push(provider.clone());
        provider
    }
    
    pub fn get_provider(&self, provider_id: Uuid) -> Option<&ServiceProvider> {
        self.providers.iter().find(|p| p.id == provider_id)
    }
    
    pub fn get_providers_by_service_type(&self, service_type: ServiceType) -> Vec<&ServiceProvider> {
        self.providers
            .iter()
            .filter(|p| p.service_types.contains(&service_type))
            .collect()
    }
    
    pub fn update_provider_rating(&mut self, provider_id: Uuid, rating: f64) -> bool {
        if let Some(provider) = self.providers.iter_mut().find(|p| p.id == provider_id) {
            provider.rating = rating;
            true
        } else {
            false
        }
    }
}

/// Сервис для управления брендами
pub struct BrandService {
    pub brands: Vec<Brand>,
}

impl BrandService {
    pub fn new() -> Self {
        Self {
            brands: Vec::new(),
        }
    }
    
    pub fn create_brand(
        &mut self,
        name: String,
        slug: String,
        description: String,
        theme: crate::unified::unified_state::BrandTheme,
        service_types: Vec<ServiceType>,
    ) -> Brand {
        let brand = Brand {
            id: Uuid::new_v4(),
            name,
            slug,
            description,
            theme,
            service_types,
        };
        self.brands.push(brand.clone());
        brand
    }
    
    pub fn get_brand(&self, brand_id: Uuid) -> Option<&Brand> {
        self.brands.iter().find(|b| b.id == brand_id)
    }
    
    pub fn get_brand_by_slug(&self, slug: &str) -> Option<&Brand> {
        self.brands.iter().find(|b| b.slug == slug)
    }
    
    pub fn update_brand_theme(&mut self, brand_id: Uuid, theme: crate::unified::unified_state::BrandTheme) -> bool {
        if let Some(brand) = self.brands.iter_mut().find(|b| b.id == brand_id) {
            brand.theme = theme;
            true
        } else {
            false
        }
    }
}

/// Тестовые данные
pub fn create_test_data() -> (UserService, OrderService, ProviderService, BrandService) {
    let mut user_service = UserService::new();
    let mut order_service = OrderService::new();
    let mut provider_service = ProviderService::new();
    let mut brand_service = BrandService::new();
    
    // Создаем тестовых пользователей
    let user1 = user_service.create_user(
        "Иван Иванов".to_string(),
        Some(123456789),
        Some("ivan@example.com".to_string()),
        Some("+79001234567".to_string()),
    );
    
    let user2 = user_service.create_user(
        "Мария Петрова".to_string(),
        Some(987654321),
        Some("maria@example.com".to_string()),
        Some("+79007654321".to_string()),
    );
    
    // Создаем тестовых исполнителей
    let provider1 = provider_service.create_provider(
        user1.id,
        vec![ServiceType::Courier, ServiceType::Taxi],
        vec!["Быстрая доставка".to_string(), "Таксо премиум".to_string()],
    );
    
    let provider2 = provider_service.create_provider(
        user2.id,
        vec![ServiceType::Restaurant, ServiceType::HomeServices],
        vec!["Итальянская кухня".to_string(), "Уборка квартир".to_string()],
    );
    
    // Создаем тестовые заказы
    let order1 = order_service.create_order(
        user1.id,
        ServiceType::Courier,
        "Доставка документов".to_string(),
        500.0,
        Some(serde_json::json!({"weight": "1kg", "address": "ул. Ленина, 1"})),
    );
    
    let order2 = order_service.create_order(
        user2.id,
        ServiceType::Restaurant,
        "Доставка пиццы".to_string(),
        1200.0,
        Some(serde_json::json!({"size": "large", "toppings": ["pepperoni", "mushrooms"]})),
    );
    
    // Назначаем исполнителей заказам
    order_service.assign_provider_to_order(order1.id, provider1.id);
    order_service.assign_provider_to_order(order2.id, provider2.id);
    
    // Создаем тестовый бренд
    let theme = crate::unified::unified_state::BrandTheme {
        primary_color: "#FF6B6B".to_string(),
        secondary_color: "#4ECDC4".to_string(),
        accent_color: "#45B7D1".to_string(),
        font_family: "Arial".to_string(),
        logo_url: Some("https://example.com/logo.png".to_string()),
        custom_css: None,
    };
    
    brand_service.create_brand(
        "TURBOTBOT".to_string(),
        "turbobot".to_string(),
        "Премиум консьерж сервис".to_string(),
        theme,
        vec![
            ServiceType::Courier,
            ServiceType::Restaurant,
            ServiceType::Taxi,
            ServiceType::HomeServices,
            ServiceType::Entertainment,
            ServiceType::Medical,
            ServiceType::Education,
            ServiceType::Business,
            ServiceType::Other,
        ],
    );
    
    (user_service, order_service, provider_service, brand_service)
}