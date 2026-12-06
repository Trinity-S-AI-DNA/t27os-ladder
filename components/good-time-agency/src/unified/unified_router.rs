use axum::{
    extract::{Query, State, Path},
    response::{Json, Response},
    http::StatusCode,
};
use serde::{Serialize, Deserialize};
use std::sync::Arc;
use uuid::Uuid;

use crate::unified::unified_state::UnifiedState;
use crate::unified::unified_services::{
    UnifiedOrder, ServiceType, OrderStatus, CreateOrderRequest, UpdateOrderRequest,
    OrderService, UserService, ProviderService, BrandService, ServiceStats,
};
use crate::unified::unified_analytics::{AnalyticsService, AnalyticsData};

/// Объединенный роутер для всех сервисов
pub async fn unified_router(
    State(state): State<Arc<UnifiedState>>,
) -> Result<Response, StatusCode> {
    // Главная страница
    Ok(Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", "application/json")
        .body(serde_json::to_string_pretty(&get_dashboard_data(&state)).unwrap())
        .unwrap())
}

/// Получить дашборд данные
pub async fn get_dashboard_data(state: &Arc<UnifiedState>) -> serde_json::Value {
    serde_json::json!({
        "platform_name": "TURBOTBOT",
        "version": "1.0.0",
        "total_users": state.woody.active_users.len(),
        "active_orders": state.woody.active_orders.len(),
        "total_revenue": state.analytics.daily_metrics.revenue + 
                        state.analytics.weekly_metrics.revenue + 
                        state.analytics.monthly_metrics.revenue,
        "services": state.services.len(),
        "brands": state.turbobot.active_brands.len(),
        "providers": state.turbobot.providers.len(),
        "system_status": "operational",
        "last_updated": chrono::Utc::now().to_rfc3339(),
    })
}

/// API: Получить все сервисы
pub async fn get_services(
    State(state): State<Arc<UnifiedState>>,
) -> Result<Json<Vec<serde_json::Value>>, StatusCode> {
    let services = state.services.iter().map(|s| {
        serde_json::json!({
            "id": s.id,
            "name": s.name,
            "service_type": format!("{:?}", s.service_type),
            "enabled": s.enabled,
            "configuration": s.configuration,
        })
    }).collect();
    
    Ok(Json(services))
}

/// API: Получить сервис по ID
pub async fn get_service_by_id(
    Path(service_id): Path<String>,
    State(state): State<Arc<UnifiedState>>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    if let Some(service) = state.services.iter().find(|s| s.id == service_id) {
        Ok(Json(serde_json::json!({
            "id": service.id,
            "name": service.name,
            "service_type": format!("{:?}", service.service_type),
            "enabled": service.enabled,
            "configuration": service.configuration,
        })))
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

/// API: Создать заказ
pub async fn create_order(
    State(state): State<Arc<UnifiedState>>,
    Json(request): Json<CreateOrderRequest>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    // Имитируем создание заказа
    let order = UnifiedOrder::new(
        Uuid::new_v4(), // TODO: Получить ID пользователя из сессии
        request.service_type,
        request.description,
        request.price,
        request.metadata,
    );
    
    // Добавляем заказ в состояние
    let mut state = state.clone();
    state.woody.active_orders.push(order.clone());
    
    Ok(Json(serde_json::json!({
        "success": true,
        "order": {
            "id": order.id,
            "service_type": format!("{:?}", order.service_type),
            "status": format!("{:?}", order.status),
            "description": order.description,
            "price": order.price,
            "created_at": order.created_at.to_rfc3339(),
        }
    })))
}

/// API: Получить заказы пользователя
pub async fn get_user_orders(
    Query(params): Query<UserOrdersQuery>,
    State(state): State<Arc<UnifiedState>>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let user_id = params.user_id.unwrap_or(Uuid::new_v4());
    let orders = state.woody.active_orders.iter()
        .filter(|o| o.user_id == user_id)
        .map(|o| {
            serde_json::json!({
                "id": o.id,
                "service_type": format!("{:?}", o.service_type),
                "status": format!("{:?}", o.status),
                "description": o.description,
                "price": o.price,
                "created_at": o.created_at.to_rfc3339(),
                "updated_at": o.updated_at.to_rfc3339(),
                "completed_at": o.completed_at.map(|t| t.to_rfc3339()),
                "rating": o.rating,
                "feedback": o.feedback,
            })
        })
        .collect::<Vec<_>>();
    
    Ok(Json(serde_json::json!({
        "orders": orders,
        "total_count": orders.len(),
        "total_pages": 1,
        "current_page": 1,
    })))
}

/// API: Обновить статус заказа
pub async fn update_order_status(
    Path(order_id): Path<Uuid>,
    State(state): State<Arc<UnifiedState>>,
    Json(request): Json<UpdateOrderRequest>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    if let Some(order) = state.woody.active_orders.iter_mut().find(|o| o.id == order_id) {
        if let Some(status) = request.status {
            order.update_status(status);
        }
        if let Some(provider_id) = request.provider_id {
            order.assign_provider(provider_id);
        }
        if let Some(rating) = request.rating {
            order.set_rating(rating);
        }
        if let Some(feedback) = request.feedback {
            order.set_feedback(feedback);
        }
        
        Ok(Json(serde_json::json!({
            "success": true,
            "order": {
                "id": order.id,
                "status": format!("{:?}", order.status),
                "updated_at": order.updated_at.to_rfc3339(),
            }
        })))
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

/// API: Отменить заказ
pub async fn cancel_order(
    Path(order_id): Path<Uuid>,
    State(state): State<Arc<UnifiedState>>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    if let Some(order) = state.woody.active_orders.iter_mut().find(|o| o.id == order_id) {
        order.update_status(OrderStatus::Cancelled);
        
        Ok(Json(serde_json::json!({
            "success": true,
            "order": {
                "id": order.id,
                "status": format!("{:?}", order.status),
                "updated_at": order.updated_at.to_rfc3339(),
            }
        })))
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

/// API: Получить статистику по сервисам
pub async fn get_service_stats(
    State(state): State<Arc<UnifiedState>>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let mut stats = Vec::new();
    
    for service_type in [
        ServiceType::Courier,
        ServiceType::Restaurant,
        ServiceType::Taxi,
        ServiceType::HomeServices,
        ServiceType::Entertainment,
        ServiceType::Medical,
        ServiceType::Education,
        ServiceType::Business,
        ServiceType::Other,
    ] {
        let service_orders = state.woody.active_orders.iter()
            .filter(|o| o.service_type == service_type)
            .collect::<Vec<_>>();
        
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
        
        stats.push(serde_json::json!({
            "service_type": format!("{:?}", service_type),
            "total_orders": total_orders,
            "completed_orders": completed_orders,
            "total_revenue": total_revenue,
            "average_rating": if average_rating.is_finite() { average_rating } else { 0.0 },
        }));
    }
    
    Ok(Json(stats))
}

/// API: Получить аналитику
pub async fn get_analytics(
    State(state): State<Arc<UnifiedState>>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    Ok(Json(serde_json::json!({
        "daily_metrics": {
            "date": state.analytics.daily_metrics.date.to_rfc3339(),
            "orders_count": state.analytics.daily_metrics.orders_count,
            "revenue": state.analytics.daily_metrics.revenue,
            "new_users": state.analytics.daily_metrics.new_users,
            "active_users": state.analytics.daily_metrics.active_users,
        },
        "weekly_metrics": {
            "week_start": state.analytics.weekly_metrics.week_start.to_rfc3339(),
            "orders_count": state.analytics.weekly_metrics.orders_count,
            "revenue": state.analytics.weekly_metrics.revenue,
            "new_users": state.analytics.weekly_metrics.new_users,
            "active_users": state.analytics.weekly_metrics.active_users,
        },
        "monthly_metrics": {
            "month": state.analytics.monthly_metrics.month,
            "orders_count": state.analytics.monthly_metrics.orders_count,
            "revenue": state.analytics.monthly_metrics.revenue,
            "new_users": state.analytics.monthly_metrics.new_users,
            "active_users": state.analytics.monthly_metrics.active_users,
        },
        "service_breakdown": state.analytics.service_breakdown,
    })))
}

/// API: Получить бренды
pub async fn get_brands(
    State(state): State<Arc<UnifiedState>>,
) -> Result<Json<Vec<serde_json::Value>>, StatusCode> {
    let brands = state.turbobot.active_brands.iter().map(|b| {
        serde_json::json!({
            "id": b.id,
            "name": b.name,
            "slug": b.slug,
            "description": b.description,
            "theme": {
                "primary_color": b.theme.primary_color,
                "secondary_color": b.theme.secondary_color,
                "accent_color": b.theme.accent_color,
                "font_family": b.theme.font_family,
                "logo_url": b.theme.logo_url,
                "custom_css": b.theme.custom_css,
            },
            "service_types": b.service_types.iter().map(|st| format!("{:?}", st)).collect::<Vec<_>>(),
        })
    }).collect();
    
    Ok(Json(brands))
}

/// API: Получить бренд по slug
pub async fn get_brand_by_slug(
    Path(slug): Path<String>,
    State(state): State<Arc<UnifiedState>>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    if let Some(brand) = state.turbobot.active_brands.iter().find(|b| b.slug == slug) {
        Ok(Json(serde_json::json!({
            "id": brand.id,
            "name": brand.name,
            "slug": brand.slug,
            "description": brand.description,
            "theme": {
                "primary_color": brand.theme.primary_color,
                "secondary_color": brand.theme.secondary_color,
                "accent_color": brand.theme.accent_color,
                "font_family": brand.theme.font_family,
                "logo_url": brand.theme.logo_url,
                "custom_css": brand.theme.custom_css,
            },
            "service_types": brand.service_types.iter().map(|st| format!("{:?}", st)).collect::<Vec<_>>(),
        })))
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

/// API: Получить исполнителей
pub async fn get_providers(
    Query(params): Query<ProvidersQuery>,
    State(state): State<Arc<UnifiedState>>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let service_type = params.service_type.map(|s| {
        match s.as_str() {
            "Courier" => ServiceType::Courier,
            "Restaurant" => ServiceType::Restaurant,
            "Taxi" => ServiceType::Taxi,
            "HomeServices" => ServiceType::HomeServices,
            "Entertainment" => ServiceType::Entertainment,
            "Medical" => ServiceType::Medical,
            "Education" => ServiceType::Education,
            "Business" => ServiceType::Business,
            "Other" => ServiceType::Other,
            _ => ServiceType::Other,
        }
    });
    
    let providers = state.turbobot.providers.iter()
        .filter(|p| {
            if let Some(ref service_type) = service_type {
                p.service_types.contains(service_type)
            } else {
                true
            }
        })
        .map(|p| {
            serde_json::json!({
                "id": p.id,
                "user_id": p.user_id,
                "service_types": p.service_types.iter().map(|st| format!("{:?}", st)).collect::<Vec<_>>(),
                "specialties": p.specialties,
                "rating": p.rating,
                "availability": {
                    "working_hours": p.availability.working_hours,
                    "timezone": p.availability.timezone,
                },
            })
        })
        .collect::<Vec<_>>();
    
    Ok(Json(serde_json::json!({
        "providers": providers,
        "total_count": providers.len(),
    })))
}

/// API: Получить исполнителя по ID
pub async fn get_provider_by_id(
    Path(provider_id): Path<Uuid>,
    State(state): State<Arc<UnifiedState>>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    if let Some(provider) = state.turbobot.providers.iter().find(|p| p.id == provider_id) {
        Ok(Json(serde_json::json!({
            "id": provider.id,
            "user_id": provider.user_id,
            "service_types": provider.service_types.iter().map(|st| format!("{:?}", st)).collect::<Vec<_>>(),
            "specialties": provider.specialties,
            "rating": provider.rating,
            "availability": {
                "working_hours": provider.availability.working_hours,
                "timezone": provider.availability.timezone,
            },
        })))
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

/// API: Обновить рейтинг исполнителя
pub async fn update_provider_rating(
    Path(provider_id): Path<Uuid>,
    State(state): State<Arc<UnifiedState>>,
    Json(rating): Json<f64>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    if let Some(provider) = state.turbobot.providers.iter_mut().find(|p| p.id == provider_id) {
        provider.rating = rating;
        
        Ok(Json(serde_json::json!({
            "success": true,
            "provider": {
                "id": provider.id,
                "rating": provider.rating,
            }
        })))
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

/// API: Получить системные настройки
pub async fn get_system_settings(
    State(state): State<Arc<UnifiedState>>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    Ok(Json(serde_json::json!({
        "maintenance_mode": state.admin.system_settings.maintenance_mode,
        "analytics_enabled": state.admin.system_settings.analytics_enabled,
        "notifications_enabled": state.admin.system_settings.notifications_enabled,
        "max_orders_per_day": state.admin.system_settings.max_orders_per_day,
        "database": {
            "url": state.config.database.url,
            "max_connections": state.config.database.max_connections,
            "min_connections": state.config.database.min_connections,
            "connection_timeout": state.config.database.connection_timeout,
        },
        "redis": {
            "url": state.config.redis.url,
            "max_connections": state.config.redis.max_connections,
            "ttl": state.config.redis.ttl,
        },
        "telegram": {
            "bot_token": "***", //masked
            "webhook_url": state.config.telegram.webhook_url,
            "admin_ids": state.config.telegram.admin_ids,
        },
        "web": {
            "host": state.config.web.host,
            "port": state.config.web.port,
            "cors_origins": state.config.web.cors_origins,
            "static_files": state.config.web.static_files,
        },
        "security": {
            "jwt_secret": "***", //masked
            "bcrypt_cost": state.config.security.bcrypt_cost,
            "rate_limit": {
                "requests_per_minute": state.config.security.rate_limit.requests_per_minute,
                "burst_size": state.config.security.rate_limit.burst_size,
            },
        },
    })))
}

/// API: Обновить системные настройки
pub async fn update_system_settings(
    State(state): State<Arc<UnifiedState>>,
    Json(settings): Json<SystemSettingsUpdate>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let mut state = state.clone();
    
    state.admin.system_settings.maintenance_mode = settings.maintenance_mode.unwrap_or(state.admin.system_settings.maintenance_mode);
    state.admin.system_settings.analytics_enabled = settings.analytics_enabled.unwrap_or(state.admin.system_settings.analytics_enabled);
    state.admin.system_settings.notifications_enabled = settings.notifications_enabled.unwrap_or(state.admin.system_settings.notifications_enabled);
    state.admin.system_settings.max_orders_per_day = settings.max_orders_per_day.unwrap_or(state.admin.system_settings.max_orders_per_day);
    
    Ok(Json(serde_json::json!({
        "success": true,
        "settings": {
            "maintenance_mode": state.admin.system_settings.maintenance_mode,
            "analytics_enabled": state.admin.system_settings.analytics_enabled,
            "notifications_enabled": state.admin.system_settings.notifications_enabled,
            "max_orders_per_day": state.admin.system_settings.max_orders_per_day,
        }
    })))
}

/// API: Получить логи
pub async fn get_logs(
    Query(params): Query<LogsQuery>,
    State(state): State<Arc<UnifiedState>>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let limit = params.limit.unwrap_or(50);
    let offset = params.offset.unwrap_or(0);
    
    let logs = state.admin.logs.iter()
        .skip(offset as usize)
        .take(limit as usize)
        .map(|log| {
            serde_json::json!({
                "id": log.id,
                "timestamp": log.timestamp.to_rfc3339(),
                "level": format!("{:?}", log.level),
                "message": log.message,
                "user_id": log.user_id,
            })
        })
        .collect::<Vec<_>>();
    
    Ok(Json(serde_json::json!({
        "logs": logs,
        "total_count": state.admin.logs.len(),
        "limit": limit,
        "offset": offset,
    })))
}

/// Запросы для API
#[derive(Serialize, Deserialize)]
pub struct UserOrdersQuery {
    pub user_id: Option<Uuid>,
    pub page: Option<i32>,
    pub limit: Option<i32>,
}

#[derive(Serialize, Deserialize)]
pub struct ProvidersQuery {
    pub service_type: Option<String>,
    pub page: Option<i32>,
    pub limit: Option<i32>,
}

#[derive(Serialize, Deserialize)]
pub struct LogsQuery {
    pub level: Option<String>,
    pub limit: Option<i32>,
    pub offset: Option<i32>,
}

#[derive(Serialize, Deserialize)]
pub struct SystemSettingsUpdate {
    pub maintenance_mode: Option<bool>,
    pub analytics_enabled: Option<bool>,
    pub notifications_enabled: Option<bool>,
    pub max_orders_per_day: Option<i32>,
}

/// Роутер Axum
pub fn create_axum_router() -> axum::Router<()> {
    axum::Router::new()
        .route("/", axum::routing::get(unified_router))
        .route("/services", axum::routing::get(get_services))
        .route("/services/:id", axum::routing::get(get_service_by_id))
        .route("/orders", axum::routing::post(create_order))
        .route("/orders/user", axum::routing::get(get_user_orders))
        .route("/orders/:id/status", axum::routing::put(update_order_status))
        .route("/orders/:id/cancel", axum::routing::post(cancel_order))
        .route("/analytics", axum::routing::get(get_analytics))
        .route("/brands", axum::routing::get(get_brands))
        .route("/brands/:slug", axum::routing::get(get_brand_by_slug))
        .route("/providers", axum::routing::get(get_providers))
        .route("/providers/:id", axum::routing::get(get_provider_by_id))
        .route("/providers/:id/rating", axum::routing::put(update_provider_rating))
        .route("/settings", axum::routing::get(get_system_settings))
        .route("/settings", axum::routing::put(update_system_settings))
        .route("/logs", axum::routing::get(get_logs))
}