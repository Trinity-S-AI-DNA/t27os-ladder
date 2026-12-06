use std::sync::Arc;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::{Serialize, Deserialize};

use crate::unified::unified_services::{UnifiedOrder, ServiceType, OrderStatus};

/// Объединенное состояние платформы
#[derive(Clone, Serialize, Deserialize)]
pub struct UnifiedState {
    /// Состояние Woody Weed Bot
    pub woody: WoodyWeedState,
    
    /// Состояние TURBOTBOT Engine
    pub turbobot: TurboBotState,
    
    /// Конфигурация сервисов
    pub services: Vec<ServiceConfig>,
    
    /// Аналитические данные
    pub analytics: AnalyticsState,
    
    /// Состояние админ панели
    pub admin: AdminState,
    
    /// Глобальные настройки
    pub config: UnifiedConfig,
}

/// Состояние Woody Weed Bot
#[derive(Clone, Serialize, Deserialize)]
pub struct WoodyWeedState {
    /// Активные пользователи
    pub active_users: Vec<WoodyUser>,
    
    /// Текущие заказы
    pub active_orders: Vec<UnifiedOrder>,
    
    /// Каталог продуктов
    pub catalog: Vec<Product>,
    
    /// Игровая механика
    pub game_state: GameState,
    
    /// Система лояльности
    pub loyalty_system: LoyaltySystem,
}

/// Состояние TURBOTBOT Engine
#[derive(Clone, Serialize, Deserialize)]
pub struct TurboBotState {
    /// Активные бренды
    pub active_brands: Vec<Brand>,
    
    /// Сервисы
    pub services: Vec<TurboBotService>,
    
    /// Исполнители
    pub providers: Vec<ServiceProvider>,
    
    /// Рабочие процессы
    pub workflows: Vec<WorkflowInstance>,
}

/// Конфигурация сервиса
#[derive(Clone, Serialize, Deserialize)]
pub struct ServiceConfig {
    pub id: String,
    pub name: String,
    pub service_type: ServiceType,
    pub enabled: bool,
    pub configuration: serde_json::Value,
}

/// Состояние аналитики
#[derive(Clone, Serialize, Deserialize)]
pub struct AnalyticsState {
    /// Метрики за сегодня
    pub daily_metrics: DailyMetrics,
    
    /// Метрики за неделю
    pub weekly_metrics: WeeklyMetrics,
    
    /// Метрики за месяц
    pub monthly_metrics: MonthlyMetrics,
    
    /// Данные по сервисам
    pub service_breakdown: std::collections::HashMap<String, ServiceMetrics>,
}

/// Состояние админ панели
#[derive(Clone, Serialize, Deserialize)]
pub struct AdminState {
    /// Текущий администратор
    pub current_admin: Option<AdminUser>,
    
    /// Настройки системы
    pub system_settings: SystemSettings,
    
    /// Логи
    pub logs: Vec<LogEntry>,
}

/// Глобальные настройки
#[derive(Clone, Serialize, Deserialize)]
pub struct UnifiedConfig {
    /// Настройки базы данных
    pub database: DatabaseConfig,
    
    /// Настройки Redis
    pub redis: RedisConfig,
    
    /// Настройки Telegram
    pub telegram: TelegramConfig,
    
    /// Настройки веб-интерфейса
    pub web: WebConfig,
    
    /// Настройки безопасности
    pub security: SecurityConfig,
}

/// Модели для Woody Weed
#[derive(Clone, Serialize, Deserialize)]
pub struct WoodyUser {
    pub id: Uuid,
    pub telegram_id: Option<i64>,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub reputation: f64,
    pub stars: i32,
    pub level: i32,
    pub garden: Garden,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Product {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub price: f64,
    pub category: String,
    pub thc_content: Option<f64>,
    pub cbd_content: Option<f64>,
    pub availability: bool,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct GameState {
    pub quests: Vec<Quest>,
    pub achievements: Vec<Achievement>,
    pub inventory: Vec<InventoryItem>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct LoyaltySystem {
    pub user_points: std::collections::HashMap<Uuid, i32>,
    pub rewards: Vec<Reward>,
    pub promotions: Vec<Promotion>,
}

/// Модели для TURBOTBOT
#[derive(Clone, Serialize, Deserialize)]
pub struct Brand {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub description: String,
    pub theme: BrandTheme,
    pub service_types: Vec<ServiceType>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct TurboBotService {
    pub id: String,
    pub name: String,
    pub description: String,
    pub icon: String,
    pub categories: Vec<Category>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ServiceProvider {
    pub id: Uuid,
    pub user_id: Uuid,
    pub service_types: Vec<ServiceType>,
    pub specialties: Vec<String>,
    pub rating: f64,
    pub availability: AvailabilitySchedule,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct WorkflowInstance {
    pub id: Uuid,
    pub workflow_type: String,
    pub status: String,
    pub data: serde_json::Value,
}

/// Модели аналитики
#[derive(Clone, Serialize, Deserialize)]
pub struct DailyMetrics {
    pub date: DateTime<Utc>,
    pub orders_count: i32,
    pub revenue: f64,
    pub new_users: i32,
    pub active_users: i32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct WeeklyMetrics {
    pub week_start: DateTime<Utc>,
    pub orders_count: i32,
    pub revenue: f64,
    pub new_users: i32,
    pub active_users: i32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct MonthlyMetrics {
    pub month: String,
    pub orders_count: i32,
    pub revenue: f64,
    pub new_users: i32,
    pub active_users: i32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ServiceMetrics {
    pub service_type: String,
    pub orders_count: i32,
    pub revenue: f64,
    pub average_rating: f64,
    pub completion_rate: f64,
}

/// Модели админ панели
#[derive(Clone, Serialize, Deserialize)]
pub struct AdminUser {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub role: AdminRole,
    pub permissions: Vec<Permission>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct SystemSettings {
    pub maintenance_mode: bool,
    pub analytics_enabled: bool,
    pub notifications_enabled: bool,
    pub max_orders_per_day: i32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub level: LogLevel,
    pub message: String,
    pub user_id: Option<Uuid>,
}

/// Модели конфигурации
#[derive(Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
    pub min_connections: u32,
    pub connection_timeout: u32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct RedisConfig {
    pub url: String,
    pub max_connections: u32,
    pub ttl: u32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct TelegramConfig {
    pub bot_token: String,
    pub webhook_url: Option<String>,
    pub admin_ids: Vec<i64>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct WebConfig {
    pub host: String,
    pub port: u16,
    pub cors_origins: Vec<String>,
    pub static_files: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct SecurityConfig {
    pub jwt_secret: String,
    pub bcrypt_cost: u32,
    pub rate_limit: RateLimitConfig,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct RateLimitConfig {
    pub requests_per_minute: i32,
    pub burst_size: i32,
}

/// Дополнительные модели
#[derive(Clone, Serialize, Deserialize)]
pub struct Garden {
    pub plants: Vec<Plant>,
    pub level: i32,
    pub experience: i32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Plant {
    pub id: Uuid,
    pub name: String,
    pub growth_stage: i32,
    pub health: i32,
    pub last_watered: DateTime<Utc>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Quest {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub requirements: Vec<QuestRequirement>,
    pub rewards: Vec<Reward>,
    pub completed: bool,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Achievement {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub icon: String,
    pub unlocked: bool,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct InventoryItem {
    pub id: Uuid,
    pub name: String,
    pub quantity: i32,
    pub category: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Reward {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub type: RewardType,
    pub value: serde_json::Value,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Promotion {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub discount: f64,
    pub valid_until: DateTime<Utc>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct BrandTheme {
    pub primary_color: String,
    pub secondary_color: String,
    pub accent_color: String,
    pub font_family: String,
    pub logo_url: Option<String>,
    pub custom_css: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub description: String,
    pub base_price: f64,
    pub duration_range: [i32; 2],
    pub skills_required: Vec<String>,
    pub availability: Vec<String>,
    pub max_requests_per_day: i32,
    pub rating_required: f64,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct AvailabilitySchedule {
    pub weekly_schedule: std::collections::HashMap<String, Vec<TimeSlot>>,
    pub working_hours: [String; 2],
    pub timezone: String,
    pub holidays: Vec<DateTime<Utc>>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct TimeSlot {
    pub start: String,
    pub end: String,
    pub is_available: bool,
    pub max_appointments: i32,
}

/// Enum'ы
#[derive(Clone, Serialize, Deserialize)]
pub enum AdminRole {
    SuperAdmin,
    Admin,
    Moderator,
}

#[derive(Clone, Serialize, Deserialize)]
pub enum Permission {
    UsersRead,
    UsersWrite,
    OrdersRead,
    OrdersWrite,
    AnalyticsRead,
    AnalyticsWrite,
    BrandsRead,
    BrandsWrite,
    SystemSettings,
}

#[derive(Clone, Serialize, Deserialize)]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
}

#[derive(Clone, Serialize, Deserialize)]
pub enum RewardType {
    Stars,
    Discount,
    Product,
    Service,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct QuestRequirement {
    pub type: String,
    pub target: i32,
    pub current: i32,
}

/// Реализация методов
impl UnifiedState {
    pub fn new() -> Self {
        Self {
            woody: WoodyWeedState::new(),
            turbobot: TurboBotState::new(),
            services: Vec::new(),
            analytics: AnalyticsState::new(),
            admin: AdminState::new(),
            config: UnifiedConfig::new(),
        }
    }
    
    pub fn get_service_by_type(&self, service_type: ServiceType) -> Option<&ServiceConfig> {
        self.services.iter().find(|s| s.service_type == service_type)
    }
    
    pub fn get_active_orders_count(&self) -> i32 {
        self.woody.active_orders.len() as i32 + 
        self.turbobot.workflows.iter().filter(|w| w.status == "active").count() as i32
    }
    
    pub fn get_total_revenue(&self) -> f64 {
        self.analytics.daily_metrics.revenue + 
        self.analytics.weekly_metrics.revenue + 
        self.analytics.monthly_metrics.revenue
    }
}

impl WoodyWeedState {
    pub fn new() -> Self {
        Self {
            active_users: Vec::new(),
            active_orders: Vec::new(),
            catalog: Vec::new(),
            game_state: GameState::new(),
            loyalty_system: LoyaltySystem::new(),
        }
    }
}

impl TurboBotState {
    pub fn new() -> Self {
        Self {
            active_brands: Vec::new(),
            services: Vec::new(),
            providers: Vec::new(),
            workflows: Vec::new(),
        }
    }
}

impl AnalyticsState {
    pub fn new() -> Self {
        Self {
            daily_metrics: DailyMetrics::new(),
            weekly_metrics: WeeklyMetrics::new(),
            monthly_metrics: MonthlyMetrics::new(),
            service_breakdown: std::collections::HashMap::new(),
        }
    }
}

impl AdminState {
    pub fn new() -> Self {
        Self {
            current_admin: None,
            system_settings: SystemSettings::new(),
            logs: Vec::new(),
        }
    }
}

impl UnifiedConfig {
    pub fn new() -> Self {
        Self {
            database: DatabaseConfig::new(),
            redis: RedisConfig::new(),
            telegram: TelegramConfig::new(),
            web: WebConfig::new(),
            security: SecurityConfig::new(),
        }
    }
}

impl DailyMetrics {
    pub fn new() -> Self {
        Self {
            date: Utc::now(),
            orders_count: 0,
            revenue: 0.0,
            new_users: 0,
            active_users: 0,
        }
    }
}

impl WeeklyMetrics {
    pub fn new() -> Self {
        Self {
            week_start: Utc::now(),
            orders_count: 0,
            revenue: 0.0,
            new_users: 0,
            active_users: 0,
        }
    }
}

impl MonthlyMetrics {
    pub fn new() -> Self {
        Self {
            month: Utc::now().format("%Y-%m").to_string(),
            orders_count: 0,
            revenue: 0.0,
            new_users: 0,
            active_users: 0,
        }
    }
}

impl SystemSettings {
    pub fn new() -> Self {
        Self {
            maintenance_mode: false,
            analytics_enabled: true,
            notifications_enabled: true,
            max_orders_per_day: 1000,
        }
    }
}

impl DatabaseConfig {
    pub fn new() -> Self {
        Self {
            url: "postgresql://localhost:5432/unified".to_string(),
            max_connections: 100,
            min_connections: 10,
            connection_timeout: 30,
        }
    }
}

impl RedisConfig {
    pub fn new() -> Self {
        Self {
            url: "redis://localhost:6379".to_string(),
            max_connections: 100,
            ttl: 3600,
        }
    }
}

impl TelegramConfig {
    pub fn new() -> Self {
        Self {
            bot_token: "".to_string(),
            webhook_url: None,
            admin_ids: Vec::new(),
        }
    }
}

impl WebConfig {
    pub fn new() -> Self {
        Self {
            host: "0.0.0.0".to_string(),
            port: 8080,
            cors_origins: vec!["http://localhost:3000".to_string()],
            static_files: "./static".to_string(),
        }
    }
}

impl SecurityConfig {
    pub fn new() -> Self {
        Self {
            jwt_secret: "your-secret-key".to_string(),
            bcrypt_cost: 12,
            rate_limit: RateLimitConfig::new(),
        }
    }
}

impl RateLimitConfig {
    pub fn new() -> Self {
        Self {
            requests_per_minute: 60,
            burst_size: 10,
        }
    }
}

impl GameState {
    pub fn new() -> Self {
        Self {
            quests: Vec::new(),
            achievements: Vec::new(),
            inventory: Vec::new(),
        }
    }
}

impl LoyaltySystem {
    pub fn new() -> Self {
        Self {
            user_points: std::collections::HashMap::new(),
            rewards: Vec::new(),
            promotions: Vec::new(),
        }
    }
}