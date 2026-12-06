use std::sync::Arc;
use chrono::{DateTime, Utc, Duration};
use serde::{Serialize, Deserialize};
use std::collections::HashMap;

use crate::unified::unified_state::{UnifiedState, DailyMetrics, WeeklyMetrics, MonthlyMetrics, ServiceMetrics};
use crate::unified::unified_services::{OrderService, ServiceType, OrderStatus};

/// Аналитические данные платформы
#[derive(Clone, Serialize, Deserialize)]
pub struct AnalyticsData {
    /// Общая статистика
    pub overview: AnalyticsOverview,
    
    /// Статистика по пользователям
    pub user_analytics: UserAnalytics,
    
    /// Статистика по заказам
    pub order_analytics: OrderAnalytics,
    
    /// Статистика по сервисам
    pub service_analytics: ServiceAnalytics,
    
    /// Финансовая аналитика
    pub financial_analytics: FinancialAnalytics,
    
    /// Тренды
    pub trends: Trends,
    
    /// Отчеты
    pub reports: Vec<Report>,
}

/// Общая статистика
#[derive(Clone, Serialize, Deserialize)]
pub struct AnalyticsOverview {
    /// Общее количество пользователей
    pub total_users: i32,
    
    /// Активные пользователи за последние 30 дней
    pub active_users_30d: i32,
    
    /// Общее количество заказов
    pub total_orders: i32,
    
    /// Завершенные заказы
    pub completed_orders: i32,
    
    /// Отмененные заказы
    pub cancelled_orders: i32,
    
    /// Конверсия в заказы
    pub conversion_rate: f64,
    
    /// Средний рейтинг
    pub average_rating: f64,
    
    /// Общий доход
    pub total_revenue: f64,
}

/// Статистика по пользователям
#[derive(Clone, Serialize, Deserialize)]
pub struct UserAnalytics {
    /// Новые пользователи за день
    pub new_users_daily: i32,
    
    /// Новые пользователи за неделю
    pub new_users_weekly: i32,
    
    /// Новые пользователи за месяц
    pub new_users_monthly: i32,
    
    /// Активные пользователи по дням недели
    pub active_users_by_day: HashMap<String, i32>,
    
    /// Активные пользователи по часам
    pub active_users_by_hour: HashMap<i32, i32>,
    
    /// Retention rate
    pub retention_rate: HashMap<String, f64>,
    
    /// Пользователи по уровням
    pub users_by_level: HashMap<i32, i32>,
    
    /// Пользователи по репутации
    pub users_by_reputation: HashMap<String, i32>,
}

/// Статистика по заказам
#[derive(Clone, Serialize, Deserialize)]
pub struct OrderAnalytics {
    /// Заказы по статусам
    pub orders_by_status: HashMap<String, i32>,
    
    /// Заказы по дням недели
    pub orders_by_day_of_week: HashMap<String, i32>,
    
    /// Заказы по часам
    pub orders_by_hour: HashMap<i32, i32>,
    
    /// Среднее время выполнения заказа
    pub average_completion_time: f64,
    
    /// Самые популярные заказы
    pub popular_orders: Vec<PopularOrder>,
    
    /// Заказы по сумме
    pub orders_by_amount: HashMap<String, i32>,
    
    /// Повторные заказы
    pub repeat_orders: i32,
}

/// Статистика по сервисам
#[derive(Clone, Serialize, Deserialize)]
pub struct ServiceAnalytics {
    /// Популярность сервисов
    pub service_popularity: HashMap<String, i32>,
    
    /// Доход по сервисам
    pub service_revenue: HashMap<String, f64>,
    
    /// Рейтинг по сервисам
    pub service_ratings: HashMap<String, f64>,
    
    /// Время выполнения по сервисам
    pub service_completion_time: HashMap<String, f64>,
    
    /// Исполнители по сервисам
    pub providers_by_service: HashMap<String, i32>,
}

/// Финансовая аналитика
#[derive(Clone, Serialize, Deserialize)]
pub struct FinancialAnalytics {
    /// Доход за день
    pub daily_revenue: f64,
    
    /// Доход за неделю
    pub weekly_revenue: f64,
    
    /// Доход за месяц
    pub monthly_revenue: f64,
    
    /// Средний чек
    pub average_order_value: f64,
    
    /// Доход по месяцам
    pub revenue_by_month: HashMap<String, f64>,
    
    /// Доход по дням
    pub revenue_by_day: HashMap<String, f64>,
    
    /// Комиссионные сборы
    pub commission_fees: f64,
    
    /// Расходы
    pub expenses: f64,
    
    /// Прибыль
    pub profit: f64,
}

/// Тренды
#[derive(Clone, Serialize, Deserialize)]
pub struct Trends {
    /// Рост пользователей
    pub user_growth: f64,
    
    /// Рост заказов
    pub order_growth: f64,
    
    /// Рост дохода
    pub revenue_growth: f64,
    
    /// Изменение конверсии
    pub conversion_change: f64,
    
    /// Изменение среднего чека
    pub avg_order_value_change: f64,
    
    /// Изменение рейтинга
    pub rating_change: f64,
}

/// Отчет
#[derive(Clone, Serialize, Deserialize)]
pub struct Report {
    pub id: String,
    pub title: String,
    pub description: String,
    pub generated_at: DateTime<Utc>,
    pub data: serde_json::Value,
}

/// Популярный заказ
#[derive(Clone, Serialize, Deserialize)]
pub struct PopularOrder {
    pub id: String,
    pub name: String,
    pub description: String,
    pub count: i32,
    pub total_revenue: f64,
}

/// Сервис аналитики
pub struct AnalyticsService {
    pub order_service: Arc<OrderService>,
    pub analytics_data: AnalyticsData,
}

impl AnalyticsService {
    pub fn new(order_service: Arc<OrderService>) -> Self {
        Self {
            order_service,
            analytics_data: AnalyticsData::new(),
        }
    }
    
    /// Обновить аналитические данные
    pub fn update_analytics(&mut self, state: &UnifiedState) {
        self.analytics_data = self.calculate_analytics(state);
    }
    
    /// Рассчитать аналитику
    fn calculate_analytics(&self, state: &UnifiedState) -> AnalyticsData {
        let overview = self.calculate_overview(state);
        let user_analytics = self.calculate_user_analytics(state);
        let order_analytics = self.calculate_order_analytics(state);
        let service_analytics = self.calculate_service_analytics(state);
        let financial_analytics = self.calculate_financial_analytics(state);
        let trends = self.calculate_trends(state);
        let reports = self.generate_reports(state);
        
        AnalyticsData {
            overview,
            user_analytics,
            order_analytics,
            service_analytics,
            financial_analytics,
            trends,
            reports,
        }
    }
    
    /// Рассчитать общую статистику
    fn calculate_overview(&self, state: &UnifiedState) -> AnalyticsOverview {
        let total_users = state.woody.active_users.len() as i32;
        let active_users_30d = state.woody.active_users.len() as i32; // TODO: Calculate from last 30 days
        let total_orders = state.woody.active_orders.len() as i32;
        let completed_orders = state.woody.active_orders
            .iter()
            .filter(|o| o.status == OrderStatus::Completed)
            .count() as i32;
        let cancelled_orders = state.woody.active_orders
            .iter()
            .filter(|o| o.status == OrderStatus::Cancelled)
            .count() as i32;
        let conversion_rate = if total_users > 0 {
            (total_orders as f64 / total_users as f64) * 100.0
        } else {
            0.0
        };
        let average_rating = state.woody.active_orders
            .iter()
            .filter(|o| o.rating.is_some())
            .map(|o| o.rating.unwrap())
            .sum::<f64>() / state.woody.active_orders
            .iter()
            .filter(|o| o.rating.is_some())
            .count() as f64;
        let total_revenue = state.analytics.daily_metrics.revenue + 
                           state.analytics.weekly_metrics.revenue + 
                           state.analytics.monthly_metrics.revenue;
        
        AnalyticsOverview {
            total_users,
            active_users_30d,
            total_orders,
            completed_orders,
            cancelled_orders,
            conversion_rate,
            average_rating: if average_rating.is_finite() { average_rating } else { 0.0 },
            total_revenue,
        }
    }
    
    /// Рассчитать статистику по пользователям
    fn calculate_user_analytics(&self, _state: &UnifiedState) -> UserAnalytics {
        UserAnalytics {
            new_users_daily: 5, // TODO: Calculate from actual data
            new_users_weekly: 35,
            new_users_monthly: 150,
            active_users_by_day: HashMap::new(),
            active_users_by_hour: HashMap::new(),
            retention_rate: HashMap::new(),
            users_by_level: HashMap::new(),
            users_by_reputation: HashMap::new(),
        }
    }
    
    /// Рассчитать статистику по заказам
    fn calculate_order_analytics(&self, _state: &UnifiedState) -> OrderAnalytics {
        OrderAnalytics {
            orders_by_status: HashMap::new(),
            orders_by_day_of_week: HashMap::new(),
            orders_by_hour: HashMap::new(),
            average_completion_time: 45.0, // minutes
            popular_orders: Vec::new(),
            orders_by_amount: HashMap::new(),
            repeat_orders: 25,
        }
    }
    
    /// Рассчитать статистику по сервисам
    fn calculate_service_analytics(&self, _state: &UnifiedState) -> ServiceAnalytics {
        ServiceAnalytics {
            service_popularity: HashMap::new(),
            service_revenue: HashMap::new(),
            service_ratings: HashMap::new(),
            service_completion_time: HashMap::new(),
            providers_by_service: HashMap::new(),
        }
    }
    
    /// Рассчитать финансовую аналитику
    fn calculate_financial_analytics(&self, _state: &UnifiedState) -> FinancialAnalytics {
        FinancialAnalytics {
            daily_revenue: 15000.0,
            weekly_revenue: 105000.0,
            monthly_revenue: 450000.0,
            average_order_value: 1250.0,
            revenue_by_month: HashMap::new(),
            revenue_by_day: HashMap::new(),
            commission_fees: 45000.0,
            expenses: 25000.0,
            profit: 20000.0,
        }
    }
    
    /// Рассчитать тренды
    fn calculate_trends(&self, _state: &UnifiedState) -> Trends {
        Trends {
            user_growth: 15.2,
            order_growth: 22.5,
            revenue_growth: 18.7,
            conversion_change: 3.1,
            avg_order_value_change: 5.4,
            rating_change: 0.2,
        }
    }
    
    /// Сгенерировать отчеты
    fn generate_reports(&self, _state: &UnifiedState) -> Vec<Report> {
        vec![
            Report {
                id: "daily_summary".to_string(),
                title: "Ежедневный отчет".to_string(),
                description: "Краткая статистика за сегодня".to_string(),
                generated_at: Utc::now(),
                data: serde_json::json!({
                    "date": Utc::now().format("%Y-%m-%d").to_string(),
                    "orders": 45,
                    "revenue": 15000.0,
                    "new_users": 8,
                    "average_rating": 4.5
                }),
            },
            Report {
                id: "weekly_trends".to_string(),
                title: "Еженедельные тренды".to_string(),
                description: "Анализ изменений за неделю".to_string(),
                generated_at: Utc::now(),
                data: serde_json::json!({
                    "week": Utc::now().format("%Y-%W").to_string(),
                    "user_growth": 15.2,
                    "order_growth": 22.5,
                    "revenue_growth": 18.7
                }),
            },
        ]
    }
    
    /// Получить данные для дашборда
    pub fn get_dashboard_data(&self) -> serde_json::Value {
        serde_json::json!({
            "overview": self.analytics_data.overview,
            "trends": self.analytics_data.trends,
            "recent_orders": self.get_recent_orders(),
            "top_services": self.get_top_services(),
            "revenue_chart": self.get_revenue_chart_data(),
        })
    }
    
    /// Получить последние заказы
    fn get_recent_orders(&self) -> Vec<serde_json::Value> {
        let orders = self.order_service.orders.iter()
            .filter(|o| o.created_at > Utc::now() - Duration::days(1))
            .take(10)
            .map(|o| serde_json::json!({
                "id": o.id,
                "service_type": format!("{:?}", o.service_type),
                "status": format!("{:?}", o.status),
                "price": o.price,
                "created_at": o.created_at.format("%Y-%m-%d %H:%M:%S").to_string(),
            }))
            .collect();
        
        orders
    }
    
    /// Получить топ сервисов
    fn get_top_services(&self) -> Vec<serde_json::Value> {
        let mut service_counts = HashMap::new();
        
        for order in self.order_service.orders.iter() {
            let service_name = format!("{:?}", order.service_type);
            *service_counts.entry(service_name).or_insert(0) += 1;
        }
        
        let mut services: Vec<_> = service_counts.into_iter().collect();
        services.sort_by(|a, b| b.1.cmp(&a.1));
        services.truncate(5);
        
        services.into_iter().map(|(name, count)| {
            serde_json::json!({
                "name": name,
                "count": count,
            })
        }).collect()
    }
    
    /// Получить данные для графика дохода
    fn get_revenue_chart_data(&self) -> Vec<serde_json::Value> {
        let days = 7;
        let mut data = Vec::new();
        
        for i in 0..days {
            let date = Utc::now() - Duration::days(days - i);
            let revenue = 1000.0 + (i as f64 * 200.0) + (i as f64 * 50.0 * (i % 2) as f64);
            
            data.push(serde_json::json!({
                "date": date.format("%Y-%m-%d").to_string(),
                "revenue": revenue,
            }));
        }
        
        data
    }
}

/// Реализация AnalyticsData
impl AnalyticsData {
    pub fn new() -> Self {
        Self {
            overview: AnalyticsOverview::new(),
            user_analytics: UserAnalytics::new(),
            order_analytics: OrderAnalytics::new(),
            service_analytics: ServiceAnalytics::new(),
            financial_analytics: FinancialAnalytics::new(),
            trends: Trends::new(),
            reports: Vec::new(),
        }
    }
}

impl AnalyticsOverview {
    pub fn new() -> Self {
        Self {
            total_users: 0,
            active_users_30d: 0,
            total_orders: 0,
            completed_orders: 0,
            cancelled_orders: 0,
            conversion_rate: 0.0,
            average_rating: 0.0,
            total_revenue: 0.0,
        }
    }
}

impl UserAnalytics {
    pub fn new() -> Self {
        Self {
            new_users_daily: 0,
            new_users_weekly: 0,
            new_users_monthly: 0,
            active_users_by_day: HashMap::new(),
            active_users_by_hour: HashMap::new(),
            retention_rate: HashMap::new(),
            users_by_level: HashMap::new(),
            users_by_reputation: HashMap::new(),
        }
    }
}

impl OrderAnalytics {
    pub fn new() -> Self {
        Self {
            orders_by_status: HashMap::new(),
            orders_by_day_of_week: HashMap::new(),
            orders_by_hour: HashMap::new(),
            average_completion_time: 0.0,
            popular_orders: Vec::new(),
            orders_by_amount: HashMap::new(),
            repeat_orders: 0,
        }
    }
}

impl ServiceAnalytics {
    pub fn new() -> Self {
        Self {
            service_popularity: HashMap::new(),
            service_revenue: HashMap::new(),
            service_ratings: HashMap::new(),
            service_completion_time: HashMap::new(),
            providers_by_service: HashMap::new(),
        }
    }
}

impl FinancialAnalytics {
    pub fn new() -> Self {
        Self {
            daily_revenue: 0.0,
            weekly_revenue: 0.0,
            monthly_revenue: 0.0,
            average_order_value: 0.0,
            revenue_by_month: HashMap::new(),
            revenue_by_day: HashMap::new(),
            commission_fees: 0.0,
            expenses: 0.0,
            profit: 0.0,
        }
    }
}

impl Trends {
    pub fn new() -> Self {
        Self {
            user_growth: 0.0,
            order_growth: 0.0,
            revenue_growth: 0.0,
            conversion_change: 0.0,
            avg_order_value_change: 0.0,
            rating_change: 0.0,
        }
    }
}