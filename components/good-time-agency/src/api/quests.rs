//! Good Time Agency — island quest routes ("Квесты по острову").
//!
//! Public catalogue + booking; admin CRUD. Quest bookings are direct
//! `confirmed` (quests have no secret-location flow; that lives on events).
use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    routing::{get, post, put},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::time::Duration;

use crate::api::auth::{
    check_admin, check_not_blocked, check_owner_lenient, validate_telegram_id_param,
};
use crate::api::orders::is_valid_idempotency_key;
use crate::api::rate_limit::{check_and_record, new_store, SlidingWindowStore};
use crate::AppState;

/// Per-telegram-id rate limit for quest bookings (mirrors events).
static QUEST_BOOK_RATE_LIMIT: std::sync::LazyLock<SlidingWindowStore> =
    std::sync::LazyLock::new(|| new_store());

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/quests", get(list_quests))
        .route("/quests/:id", get(get_quest))
        .route("/quests/:id/book", post(book_quest))
        .route("/quests/my-bookings", get(my_quest_bookings))
        .route(
            "/quests/bookings/:booking_id/cancel",
            put(cancel_my_quest_booking),
        )
        // Admin
        .route("/admin/quests", get(list_admin_quests).post(create_quest))
        .route("/admin/quests/:id", put(update_quest).delete(delete_quest))
        .route("/admin/quests/:id/bookings", get(list_quest_bookings))
        .route(
            "/admin/quests/:id/bookings/:booking_id/cancel",
            put(cancel_quest_booking),
        )
}

fn quest_err(code: StatusCode, slug: &str) -> (StatusCode, Json<Value>) {
    (code, Json(json!({ "error": slug })))
}

fn quest_id_ok(id: &str) -> Result<(), StatusCode> {
    if id.is_empty() || id.len() > 64 || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    {
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok(())
}

fn row_to_json(row: &sea_orm::QueryResult) -> Value {
    let photos: Value = row
        .try_get::<Value>("", "photos")
        .unwrap_or_else(|_| Value::Array(vec![]));
    json!({
        "id": row.try_get::<String>("", "id").unwrap_or_default(),
        "title": row.try_get::<String>("", "title").unwrap_or_default(),
        "title_en": row.try_get::<Option<String>>("", "title_en").ok().flatten(),
        "description": row.try_get::<String>("", "description").unwrap_or_default(),
        "description_en": row.try_get::<Option<String>>("", "description_en").ok().flatten(),
        "duration_minutes": row.try_get::<i32>("", "duration_minutes").unwrap_or(120),
        "difficulty": row.try_get::<String>("", "difficulty").unwrap_or_else(|_| "easy".into()),
        "price_baht": row.try_get::<Option<f64>>("", "price_baht").ok().flatten(),
        "image_url": row.try_get::<Option<String>>("", "image_url").ok().flatten(),
        "photos": photos,
        "conditions": row.try_get::<Option<String>>("", "conditions").ok().flatten(),
        "conditions_en": row.try_get::<Option<String>>("", "conditions_en").ok().flatten(),
        "meeting_point": row.try_get::<Option<String>>("", "meeting_point").ok().flatten(),
        "max_seats": row.try_get::<Option<i32>>("", "max_seats").ok().flatten(),
        "is_active": row.try_get::<bool>("", "is_active").unwrap_or(true),
    })
}

const QUEST_COLUMNS: &str =
    "q.id, q.title, q.title_en, q.description, q.description_en, q.duration_minutes, \
     q.difficulty, q.price_baht::float8 AS price_baht, q.image_url, q.photos, q.conditions, \
     q.conditions_en, q.meeting_point, q.max_seats, q.is_active";

async fn list_quests(
    State(state): State<AppState>,
    Query(q): Query<HashMap<String, String>>,
) -> Result<Json<Value>, StatusCode> {
    use sea_orm::{ConnectionTrait, DbBackend, Statement};
    let limit = q
        .get("limit")
        .and_then(|s| s.parse::<i64>().ok())
        .map(|n| n.clamp(1, 100))
        .unwrap_or(50);
    let sql = format!(
        "SELECT {QUEST_COLUMNS} FROM quests q WHERE q.is_active = TRUE ORDER BY q.created_at DESC LIMIT {}",
        limit
    );
    let rows = state
        .db
        .orm
        .query_all(Statement::from_string(DbBackend::Postgres, sql))
        .await
        .map_err(|e| {
            tracing::error!("list_quests: {e}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    Ok(Json(json!({
        "quests": rows.iter().map(row_to_json).collect::<Vec<_>>(),
    })))
}

async fn get_quest(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Value>, StatusCode> {
    use sea_orm::{ConnectionTrait, DbBackend, Statement};
    quest_id_ok(&id)?;
    let sql = format!("SELECT {QUEST_COLUMNS} FROM quests q WHERE q.id = $1");
    let row = state
        .db
        .orm
        .query_one(Statement::from_sql_and_values(
            DbBackend::Postgres,
            &sql,
            [id.into()],
        ))
        .await
        .map_err(|e| {
            tracing::error!("get_quest: {e}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .filter(|r| r.try_get::<bool>("", "is_active").unwrap_or(false));
    match row {
        Some(r) => Ok(Json(row_to_json(&r))),
        None => Err(StatusCode::NOT_FOUND),
    }
}

#[derive(Deserialize)]
struct BookQuestRequest {
    telegram_id: i64,
    seats: Option<i32>,
}

async fn book_quest(
    headers: HeaderMap,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<BookQuestRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    use sea_orm::{ConnectionTrait, DbBackend, Statement};
    quest_id_ok(&id).map_err(|c| quest_err(c, "invalid_quest_id"))?;
    validate_telegram_id_param(req.telegram_id).map_err(|c| quest_err(c, "invalid_telegram_id"))?;

    let _owner_id = check_owner_lenient(&headers, &state, req.telegram_id, "quest_book")
        .map_err(|c| quest_err(c, "unauthorized"))?;
    check_not_blocked(&state, req.telegram_id)
        .await
        .map_err(|c| quest_err(c, "blocked"))?;

    let rate_key = format!("quest_book:{}", req.telegram_id);
    if !check_and_record(
        &QUEST_BOOK_RATE_LIMIT,
        &rate_key,
        Duration::from_secs(60),
        5,
        4096,
    )
    .await
    {
        crate::metrics::rate_limit_blocked("quest_booking");
        return Err(quest_err(StatusCode::TOO_MANY_REQUESTS, "too_fast"));
    }

    // MVP: one seat per booking, same policy as events.
    let seats = match req.seats {
        None => 1,
        Some(1) => 1,
        Some(_) => return Err(quest_err(StatusCode::BAD_REQUEST, "invalid_request")),
    };

    let idem_key: Option<String> = headers
        .get("x-idempotency-key")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    if let Some(ref k) = idem_key {
        if !is_valid_idempotency_key(k) {
            return Err(quest_err(StatusCode::BAD_REQUEST, "invalid_request"));
        }
    }
    if let Some(ref k) = idem_key {
        let existing = state
            .db
            .orm
            .query_one(Statement::from_sql_and_values(
                DbBackend::Postgres,
                "SELECT id FROM quest_bookings WHERE idempotency_key = $1",
                [k.clone().into()],
            ))
            .await
            .map_err(|e| {
                tracing::error!("book_quest idem lookup: {e}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({"error":"server_error"})),
                )
            })?;
        if let Some(row) = existing {
            let bid: String = row.try_get("", "id").unwrap_or_default();
            return Ok(Json(
                json!({ "success": true, "booking_id": bid, "seats": seats, "duplicate": true }),
            ));
        }
    }

    let quest = state
        .db
        .orm
        .query_one(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "SELECT id, title, max_seats FROM quests WHERE id = $1 AND is_active = TRUE FOR UPDATE",
            [id.clone().into()],
        ))
        .await
        .map_err(|e| {
            tracing::error!("book_quest lookup: {e}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error":"server_error"})),
            )
        })?;
    let quest = match quest {
        Some(q) => q,
        None => return Err(quest_err(StatusCode::NOT_FOUND, "quest_not_found")),
    };
    let max_seats: Option<i32> = quest.try_get("", "max_seats").ok().flatten();
    if let Some(cap) = max_seats {
        let taken = state
            .db
            .orm
            .query_one(Statement::from_sql_and_values(
                DbBackend::Postgres,
                "SELECT COALESCE(SUM(seats), 0)::int AS taken FROM quest_bookings WHERE quest_id = $1 AND status = 'confirmed'",
                [id.clone().into()],
            ))
            .await
            .map_err(|e| {
                tracing::error!("book_quest capacity: {e}");
                (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"server_error"})))
            })?
            .and_then(|r| r.try_get::<i32>("", "taken").ok())
            .unwrap_or(0);
        if taken + seats > cap {
            return Err(quest_err(StatusCode::CONFLICT, "sold_out"));
        }
    }

    let (booker_username, booker_first_name) = booker_identity(&headers, &state);
    let booking_id = uuid::Uuid::new_v4().to_string();
    state
        .db
        .orm
        .execute(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "INSERT INTO quest_bookings (id, quest_id, telegram_id, seats, status, idempotency_key, username, first_name) \
             VALUES ($1, $2, $3, $4, 'confirmed', $5, $6, $7)",
            [
                booking_id.clone().into(),
                id.clone().into(),
                req.telegram_id.into(),
                seats.into(),
                Option::<String>::from(idem_key.clone()).into(),
                booker_username.into(),
                booker_first_name.into(),
            ],
        ))
        .await
        .map_err(|e| {
            tracing::error!("book_quest insert: {e}");
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error":"server_error"})))
        })?;

    crate::metrics::event_booking_created("confirmed");
    Ok(Json(
        json!({ "success": true, "booking_id": booking_id, "seats": seats }),
    ))
}

fn booker_identity(headers: &HeaderMap, _state: &AppState) -> (Option<String>, Option<String>) {
    let username = headers
        .get("x-telegram-username")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());
    let first_name = headers
        .get("x-telegram-first-name")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());
    (username, first_name)
}

async fn my_quest_bookings(
    headers: HeaderMap,
    State(state): State<AppState>,
    Query(q): Query<HashMap<String, String>>,
) -> Result<Json<Value>, StatusCode> {
    use sea_orm::{ConnectionTrait, DbBackend, Statement};
    let telegram_id = q
        .get("telegram_id")
        .and_then(|s| s.parse::<i64>().ok())
        .ok_or(StatusCode::BAD_REQUEST)?;
    validate_telegram_id_param(telegram_id)?;
    let _owner = check_owner_lenient(&headers, &state, telegram_id, "quest_book")
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    let rows = state
        .db
        .orm
        .query_all(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "SELECT qb.id, qb.quest_id, qb.seats, qb.status, qb.created_at, q.title, q.title_en, \
             q.duration_minutes, q.meeting_point, q.image_url \
             FROM quest_bookings qb JOIN quests q ON q.id = qb.quest_id \
             WHERE qb.telegram_id = $1 AND qb.status IN ('confirmed','pending_confirmation') \
             ORDER BY qb.created_at DESC LIMIT 100",
            [telegram_id.into()],
        ))
        .await
        .map_err(|e| {
            tracing::error!("my_quest_bookings: {e}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    let bookings: Vec<Value> = rows
        .iter()
        .map(|r| {
            json!({
                "id": r.try_get::<String>("", "id").unwrap_or_default(),
                "quest_id": r.try_get::<String>("", "quest_id").unwrap_or_default(),
                "kind": "quest",
                "title": r.try_get::<String>("", "title").unwrap_or_default(),
                "title_en": r.try_get::<Option<String>>("", "title_en").ok().flatten(),
                "duration_minutes": r.try_get::<i32>("", "duration_minutes").unwrap_or(120),
                "meeting_point": r.try_get::<Option<String>>("", "meeting_point").ok().flatten(),
                "image_url": r.try_get::<Option<String>>("", "image_url").ok().flatten(),
                "seats": r.try_get::<i32>("", "seats").unwrap_or(1),
                "status": r.try_get::<String>("", "status").unwrap_or_else(|_| "confirmed".into()),
            })
        })
        .collect();
    Ok(Json(json!({ "bookings": bookings })))
}

// ─── Admin ───────────────────────────────────────────────────────────────────

/// User-initiated cancellation of their own quest booking.
async fn cancel_my_quest_booking(
    headers: HeaderMap,
    State(state): State<AppState>,
    Query(q): Query<HashMap<String, String>>,
    Path(booking_id): Path<String>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    use sea_orm::{ConnectionTrait, DbBackend, Statement};
    let telegram_id = q
        .get("telegram_id")
        .and_then(|s| s.parse::<i64>().ok())
        .ok_or_else(|| quest_err(StatusCode::BAD_REQUEST, "invalid_telegram_id"))?;
    validate_telegram_id_param(telegram_id).map_err(|c| quest_err(c, "invalid_telegram_id"))?;
    let _owner = check_owner_lenient(&headers, &state, telegram_id, "quest_book")
        .map_err(|c| quest_err(c, "unauthorized"))?;

    let res = state
        .db
        .orm
        .execute(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "UPDATE quest_bookings SET status = 'cancelled' \
             WHERE id = $1 AND telegram_id = $2 AND status IN ('confirmed','pending_confirmation')",
            [booking_id.into(), telegram_id.into()],
        ))
        .await
        .map_err(|e| {
            tracing::error!("cancel_my_quest_booking: {e}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error":"server_error"})),
            )
        })?;
    if res.rows_affected() == 0 {
        return Err(quest_err(StatusCode::NOT_FOUND, "booking_not_found"));
    }
    Ok(Json(json!({ "success": true })))
}

#[derive(Deserialize)]
struct QuestRequest {
    title: String,
    title_en: Option<String>,
    description: String,
    description_en: Option<String>,
    duration_minutes: Option<i32>,
    difficulty: Option<String>,
    price_baht: Option<f64>,
    image_url: Option<String>,
    photos: Option<Vec<String>>,
    conditions: Option<String>,
    conditions_en: Option<String>,
    meeting_point: Option<String>,
    max_seats: Option<i32>,
    is_active: Option<bool>,
}

fn photos_json(photos: &Option<Vec<String>>) -> Value {
    Value::Array(
        photos
            .clone()
            .unwrap_or_default()
            .into_iter()
            .map(Value::String)
            .collect(),
    )
}

async fn list_admin_quests(
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Result<Json<Value>, StatusCode> {
    use sea_orm::{ConnectionTrait, DbBackend, Statement};
    check_admin(&headers, &state)?;
    let sql = format!("SELECT {QUEST_COLUMNS} FROM quests q ORDER BY q.created_at DESC LIMIT 200");
    let rows = state
        .db
        .orm
        .query_all(Statement::from_string(DbBackend::Postgres, sql))
        .await
        .map_err(|e| {
            tracing::error!("list_admin_quests: {e}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    Ok(Json(json!({
        "quests": rows.iter().map(row_to_json).collect::<Vec<_>>(),
    })))
}

async fn create_quest(
    headers: HeaderMap,
    State(state): State<AppState>,
    Json(req): Json<QuestRequest>,
) -> Result<Json<Value>, StatusCode> {
    use sea_orm::{ConnectionTrait, DbBackend, Statement};
    check_admin(&headers, &state)?;
    if req.title.trim().is_empty() || req.description.trim().is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    let id = uuid::Uuid::new_v4().to_string();
    state
        .db
        .orm
        .execute(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "INSERT INTO quests (id, title, title_en, description, description_en, duration_minutes, \
             difficulty, price_baht, image_url, photos, conditions, conditions_en, meeting_point, max_seats, is_active) \
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15)",
            [
                id.clone().into(),
                req.title.trim().into(),
                req.title_en.clone().filter(|s| !s.trim().is_empty()).into(),
                req.description.trim().into(),
                req.description_en.clone().filter(|s| !s.trim().is_empty()).into(),
                req.duration_minutes.unwrap_or(120).clamp(15, 1440).into(),
                req.difficulty.clone().unwrap_or_else(|| "easy".into()).into(),
                req.price_baht.filter(|v| *v >= 0.0).into(),
                req.image_url.clone().filter(|s| !s.trim().is_empty()).into(),
                photos_json(&req.photos).into(),
                req.conditions.clone().filter(|s| !s.trim().is_empty()).into(),
                req.conditions_en.clone().filter(|s| !s.trim().is_empty()).into(),
                req.meeting_point.clone().filter(|s| !s.trim().is_empty()).into(),
                req.max_seats.filter(|n| *n > 0).into(),
                req.is_active.unwrap_or(true).into(),
            ],
        ))
        .await
        .map_err(|e| {
            tracing::error!("create_quest: {e}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    Ok(Json(json!({ "success": true, "id": id })))
}

async fn update_quest(
    headers: HeaderMap,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<QuestRequest>,
) -> Result<Json<Value>, StatusCode> {
    use sea_orm::{ConnectionTrait, DbBackend, Statement};
    check_admin(&headers, &state)?;
    quest_id_ok(&id)?;
    state
        .db
        .orm
        .execute(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "UPDATE quests SET title = $2, title_en = $3, description = $4, description_en = $5, \
             duration_minutes = $6, difficulty = $7, price_baht = $8, image_url = $9, photos = $10, \
             conditions = $11, conditions_en = $12, meeting_point = $13, max_seats = $14, \
             is_active = $15, updated_at = NOW() WHERE id = $1",
            [
                id.clone().into(),
                req.title.trim().into(),
                req.title_en.clone().filter(|s| !s.trim().is_empty()).into(),
                req.description.trim().into(),
                req.description_en.clone().filter(|s| !s.trim().is_empty()).into(),
                req.duration_minutes.unwrap_or(120).clamp(15, 1440).into(),
                req.difficulty.clone().unwrap_or_else(|| "easy".into()).into(),
                req.price_baht.filter(|v| *v >= 0.0).into(),
                req.image_url.clone().filter(|s| !s.trim().is_empty()).into(),
                photos_json(&req.photos).into(),
                req.conditions.clone().filter(|s| !s.trim().is_empty()).into(),
                req.conditions_en.clone().filter(|s| !s.trim().is_empty()).into(),
                req.meeting_point.clone().filter(|s| !s.trim().is_empty()).into(),
                req.max_seats.filter(|n| *n > 0).into(),
                req.is_active.unwrap_or(true).into(),
            ],
        ))
        .await
        .map_err(|e| {
            tracing::error!("update_quest: {e}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    Ok(Json(json!({ "success": true })))
}

async fn delete_quest(
    headers: HeaderMap,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Value>, StatusCode> {
    use sea_orm::{ConnectionTrait, DbBackend, Statement};
    check_admin(&headers, &state)?;
    quest_id_ok(&id)?;
    state
        .db
        .orm
        .execute(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "DELETE FROM quests WHERE id = $1",
            [id.into()],
        ))
        .await
        .map_err(|e| {
            tracing::error!("delete_quest: {e}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    Ok(Json(json!({ "success": true })))
}

async fn list_quest_bookings(
    headers: HeaderMap,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Value>, StatusCode> {
    use sea_orm::{ConnectionTrait, DbBackend, Statement};
    check_admin(&headers, &state)?;
    quest_id_ok(&id)?;
    let rows = state
        .db
        .orm
        .query_all(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "SELECT qb.id, qb.telegram_id, qb.seats, qb.status, qb.username, qb.first_name, qb.created_at \
             FROM quest_bookings qb WHERE qb.quest_id = $1 ORDER BY qb.created_at DESC LIMIT 500",
            [id.into()],
        ))
        .await
        .map_err(|e| {
            tracing::error!("list_quest_bookings: {e}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    let bookings: Vec<Value> = rows
        .iter()
        .map(|r| {
            json!({
                "id": r.try_get::<String>("", "id").unwrap_or_default(),
                "telegram_id": r.try_get::<i64>("", "telegram_id").unwrap_or(0),
                "seats": r.try_get::<i32>("", "seats").unwrap_or(1),
                "status": r.try_get::<String>("", "status").unwrap_or_default(),
                "username": r.try_get::<Option<String>>("", "username").ok().flatten(),
                "first_name": r.try_get::<Option<String>>("", "first_name").ok().flatten(),
            })
        })
        .collect();
    Ok(Json(json!({ "bookings": bookings })))
}

async fn cancel_quest_booking(
    headers: HeaderMap,
    State(state): State<AppState>,
    Path((id, booking_id)): Path<(String, String)>,
) -> Result<Json<Value>, StatusCode> {
    use sea_orm::{ConnectionTrait, DbBackend, Statement};
    check_admin(&headers, &state)?;
    quest_id_ok(&id)?;
    state
        .db
        .orm
        .execute(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "UPDATE quest_bookings SET status = 'cancelled' WHERE id = $1 AND quest_id = $2",
            [booking_id.into(), id.into()],
        ))
        .await
        .map_err(|e| {
            tracing::error!("cancel_quest_booking: {e}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    Ok(Json(json!({ "success": true })))
}
