//! Admin-authored quests shown from Profile → Quests.
//!
//! This is separate from the physical pirate QR hunt. A profile quest is one
//! of any number of stories whose stages are unlocked, in order, by code word.

use crate::api::auth::{check_admin, check_not_blocked, validate_init_data};
use crate::api::validate_url;
use crate::trios::profile_quests::{classify_quest, normalize_code_word, QuestLifecycle};
use crate::AppState;
use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    routing::{get, post, put},
    Json, Router,
};
use hmac::{Hmac, Mac};
use sea_orm::{ConnectionTrait, DbBackend, Statement, TransactionTrait};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::Sha256;
use std::collections::BTreeMap;

type HmacSha256 = Hmac<Sha256>;

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route("/profile-quests", get(list_for_player))
        .route("/profile-quests/:id/enter", post(enter_quest))
        .route("/profile-quests/:id/unlock", post(unlock_stage))
        .route(
            "/profile-quests/admin",
            get(admin_list).post(admin_create_quest),
        )
        .route(
            "/profile-quests/admin/:id",
            put(admin_update_quest).delete(admin_delete_quest),
        )
        .route("/profile-quests/admin/:id/stages", post(admin_create_stage))
        .route(
            "/profile-quests/admin/stages/:id",
            put(admin_update_stage).delete(admin_delete_stage),
        )
}

fn db_err(label: &'static str) -> impl Fn(sea_orm::DbErr) -> StatusCode {
    move |error| {
        tracing::error!("profile_quests {label}: {error}");
        StatusCode::INTERNAL_SERVER_ERROR
    }
}

fn player(headers: &HeaderMap, state: &AppState) -> Result<i64, StatusCode> {
    let init = headers
        .get("X-Telegram-Init-Data")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    validate_init_data(init, &state.config.bot_token)
        .map(|user| user.id)
        .ok_or(StatusCode::UNAUTHORIZED)
}

fn code_hash(secret: &str, code_word: &str) -> Result<String, StatusCode> {
    let normal = normalize_code_word(code_word);
    if normal.is_empty() || normal.chars().count() > 128 {
        return Err(StatusCode::BAD_REQUEST);
    }
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    mac.update(normal.as_bytes());
    Ok(hex::encode(mac.finalize().into_bytes()))
}

fn code_matches(secret: &str, candidate: &str, expected_hex: &str) -> bool {
    let normal = normalize_code_word(candidate);
    if normal.is_empty() || normal.chars().count() > 128 {
        return false;
    }
    let Ok(expected) = hex::decode(expected_hex) else {
        return false;
    };
    let Ok(mut mac) = HmacSha256::new_from_slice(secret.as_bytes()) else {
        return false;
    };
    mac.update(normal.as_bytes());
    mac.verify_slice(&expected).is_ok()
}

fn text(value: Option<String>, max: usize) -> Result<String, StatusCode> {
    let value = value.unwrap_or_default().trim().to_string();
    if value.chars().count() > max {
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok(value)
}

fn required(value: Option<String>, max: usize) -> Result<String, StatusCode> {
    let value = text(value, max)?;
    if value.is_empty() {
        Err(StatusCode::BAD_REQUEST)
    } else {
        Ok(value)
    }
}

#[derive(Default)]
struct QuestView {
    id: i64,
    title: String,
    title_en: String,
    description: String,
    description_en: String,
    image_url: String,
    is_published: bool,
    is_locked: bool,
    entered: bool,
    stages: Vec<StageView>,
}

struct StageView {
    id: i64,
    stage_order: i32,
    title: String,
    title_en: String,
    body: String,
    body_en: String,
    image_url: String,
    is_active: bool,
    completed_at: Option<String>,
}

async fn list_for_player(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    let telegram_id = player(&headers, &state)?;
    check_not_blocked(&state, telegram_id).await?;

    let rows = state
        .db
        .orm
        .query_all(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "SELECT q.id AS quest_id, q.title AS quest_title, q.title_en AS quest_title_en, \
                    q.description AS quest_description, q.description_en AS quest_description_en, \
                    q.image_url AS quest_image_url, q.is_published, q.sort_order, \
                    (q.unlock_code_hash <> '') AS is_locked, \
                    EXISTS (SELECT 1 FROM profile_quest_entries e \
                             WHERE e.telegram_id = $1 AND e.quest_id = q.id) AS entered, \
                    s.id AS stage_id, s.stage_order, s.title AS stage_title, s.title_en AS stage_title_en, \
                    s.body AS stage_body, s.body_en AS stage_body_en, \
                    s.image_url AS stage_image_url, s.is_active AS stage_is_active, \
                    to_char(p.completed_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS completed_at \
               FROM profile_quests q \
               JOIN profile_quest_stages s ON s.quest_id = q.id \
               LEFT JOIN profile_quest_progress p \
                 ON p.telegram_id = $1 AND p.quest_id = q.id AND p.stage_id = s.id \
              WHERE (s.is_active OR p.stage_id IS NOT NULL) \
                AND (q.is_published OR EXISTS (SELECT 1 FROM profile_quest_progress seen \
                                                WHERE seen.telegram_id = $1 AND seen.quest_id = q.id)) \
              ORDER BY q.sort_order, q.id, s.stage_order",
            [telegram_id.into()],
        ))
        .await
        .map_err(db_err("list"))?;

    let mut quests: BTreeMap<(i32, i64), QuestView> = BTreeMap::new();
    for row in rows {
        let id = row.try_get::<i64>("", "quest_id").unwrap_or(0);
        let order = row.try_get::<i32>("", "sort_order").unwrap_or(0);
        let quest = quests.entry((order, id)).or_insert_with(|| QuestView {
            id,
            title: row.try_get("", "quest_title").unwrap_or_default(),
            title_en: row.try_get("", "quest_title_en").unwrap_or_default(),
            description: row.try_get("", "quest_description").unwrap_or_default(),
            description_en: row.try_get("", "quest_description_en").unwrap_or_default(),
            image_url: row.try_get("", "quest_image_url").unwrap_or_default(),
            is_published: row.try_get("", "is_published").unwrap_or(false),
            is_locked: row.try_get("", "is_locked").unwrap_or(false),
            entered: row.try_get("", "entered").unwrap_or(false),
            stages: Vec::new(),
        });
        quest.stages.push(StageView {
            id: row.try_get("", "stage_id").unwrap_or(0),
            stage_order: row.try_get("", "stage_order").unwrap_or(0),
            title: row.try_get("", "stage_title").unwrap_or_default(),
            title_en: row.try_get("", "stage_title_en").unwrap_or_default(),
            body: row.try_get("", "stage_body").unwrap_or_default(),
            body_en: row.try_get("", "stage_body_en").unwrap_or_default(),
            image_url: row.try_get("", "stage_image_url").unwrap_or_default(),
            is_active: row.try_get("", "stage_is_active").unwrap_or(true),
            completed_at: row.try_get("", "completed_at").ok(),
        });
    }

    let mut active = Vec::new();
    let mut completed = Vec::new();
    for (_, quest) in quests {
        let active_total = quest.stages.iter().filter(|stage| stage.is_active).count();
        let active_done = quest
            .stages
            .iter()
            .filter(|stage| stage.is_active && stage.completed_at.is_some())
            .count();
        let archived_done = quest
            .stages
            .iter()
            .filter(|stage| stage.completed_at.is_some())
            .count();
        let Some(lifecycle) = classify_quest(quest.is_published, active_total, active_done) else {
            continue;
        };
        let next_stage_order = quest
            .stages
            .iter()
            .find(|stage| stage.is_active && stage.completed_at.is_none())
            .map(|stage| stage.stage_order);
        let visible_stages = quest
            .stages
            .iter()
            // The answer unlocks the stage itself. Sending the next photo and
            // text early would let browser DevTools bypass the lock.
            .filter(|stage| stage.completed_at.is_some())
            .map(|stage| {
                json!({
                    "id": stage.id,
                    "stage_order": stage.stage_order,
                    "title": stage.title,
                    "title_en": stage.title_en,
                    "body": stage.body,
                    "body_en": stage.body_en,
                    "image_url": stage.image_url,
                    "completed_at": stage.completed_at,
                })
            })
            .collect::<Vec<_>>();
        let (shown_done, shown_total) = match lifecycle {
            QuestLifecycle::Active => (active_done, active_total),
            QuestLifecycle::Completed => (archived_done, archived_done),
        };
        // A gated quest a player has not entered yet: the card is visible
        // (that is where they type the word), but to them it is still closed.
        let locked_for_player = quest.is_locked && !quest.entered;
        let item = json!({
            "id": quest.id,
            "title": quest.title,
            "title_en": quest.title_en,
            "description": quest.description,
            "description_en": quest.description_en,
            "image_url": quest.image_url,
            "completed_stages": shown_done,
            "total_stages": shown_total,
            "next_stage_order": if locked_for_player { None } else { next_stage_order },
            "locked": locked_for_player,
            "stages": visible_stages,
        });
        match lifecycle {
            QuestLifecycle::Active => active.push(item),
            QuestLifecycle::Completed => completed.push(item),
        }
    }
    Ok(Json(json!({"active": active, "completed": completed})))
}

#[derive(Deserialize)]
struct UnlockRequest {
    code_word: String,
}

/// The guest's way *into* a gated quest: one code word, checked exactly like a
/// stage's. Open quests (no word configured) answer success without writing
/// anything — an entry row only means something behind a gate.
async fn enter_quest(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(quest_id): Path<i64>,
    Json(request): Json<UnlockRequest>,
) -> Result<Json<Value>, StatusCode> {
    let telegram_id = player(&headers, &state)?;
    check_not_blocked(&state, telegram_id).await?;
    let txn = state.db.orm.begin().await.map_err(db_err("enter begin"))?;
    let quest = txn
        .query_one(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "SELECT q.unlock_code_hash, \
                    EXISTS (SELECT 1 FROM profile_quest_entries e \
                             WHERE e.telegram_id = $2 AND e.quest_id = q.id) AS entered \
               FROM profile_quests q \
              WHERE q.id = $1 AND q.is_published",
            [quest_id.into(), telegram_id.into()],
        ))
        .await
        .map_err(db_err("enter quest"))?;
    let Some(quest) = quest else {
        return Err(StatusCode::NOT_FOUND);
    };
    let expected = quest
        .try_get::<String>("", "unlock_code_hash")
        .unwrap_or_default();
    if expected.is_empty() {
        // Nothing to enter: the quest is open to everyone.
        txn.commit().await.map_err(db_err("enter commit"))?;
        return Ok(Json(json!({"success": true, "newly_entered": false})));
    }
    if quest.try_get::<bool>("", "entered").unwrap_or(false) {
        txn.commit().await.map_err(db_err("enter commit"))?;
        return Ok(Json(json!({"success": true, "newly_entered": false})));
    }
    if !code_matches(&state.config.bot_token, &request.code_word, &expected) {
        txn.commit().await.map_err(db_err("enter commit"))?;
        return Ok(Json(
            json!({"success": false, "error": "wrong_code", "message": "Неверное кодовое слово"}),
        ));
    }
    let result = txn
        .execute(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "INSERT INTO profile_quest_entries (telegram_id, quest_id) \
             VALUES ($1, $2) ON CONFLICT (telegram_id, quest_id) DO NOTHING",
            [telegram_id.into(), quest_id.into()],
        ))
        .await
        .map_err(db_err("enter insert"))?;
    txn.commit().await.map_err(db_err("enter commit"))?;
    Ok(Json(
        json!({"success": true, "newly_entered": result.rows_affected() == 1}),
    ))
}

async fn unlock_stage(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(quest_id): Path<i64>,
    Json(request): Json<UnlockRequest>,
) -> Result<Json<Value>, StatusCode> {
    let telegram_id = player(&headers, &state)?;
    check_not_blocked(&state, telegram_id).await?;
    let txn = state.db.orm.begin().await.map_err(db_err("unlock begin"))?;
    let stage = txn
        .query_one(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "SELECT s.id, s.code_hash \
               FROM profile_quests q \
               JOIN profile_quest_stages s ON s.quest_id = q.id AND s.is_active \
              WHERE q.id = $1 AND q.is_published \
                AND (q.unlock_code_hash = '' OR EXISTS (SELECT 1 FROM profile_quest_entries e \
                                 WHERE e.telegram_id = $2 AND e.quest_id = q.id)) \
                AND NOT EXISTS (SELECT 1 FROM profile_quest_progress p \
                                 WHERE p.telegram_id = $2 AND p.stage_id = s.id) \
              ORDER BY s.stage_order LIMIT 1 FOR UPDATE OF s",
            [quest_id.into(), telegram_id.into()],
        ))
        .await
        .map_err(db_err("unlock stage"))?;
    let Some(stage) = stage else {
        return Err(StatusCode::NOT_FOUND);
    };
    let stage_id = stage
        .try_get::<i64>("", "id")
        .map_err(db_err("unlock id"))?;
    let expected = stage.try_get::<String>("", "code_hash").unwrap_or_default();
    if !code_matches(&state.config.bot_token, &request.code_word, &expected) {
        return Ok(Json(
            json!({"success": false, "error": "wrong_code", "message": "Неверное кодовое слово"}),
        ));
    }
    let result = txn
        .execute(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "INSERT INTO profile_quest_progress (telegram_id, quest_id, stage_id) \
             VALUES ($1, $2, $3) ON CONFLICT (telegram_id, stage_id) DO NOTHING",
            [telegram_id.into(), quest_id.into(), stage_id.into()],
        ))
        .await
        .map_err(db_err("unlock insert"))?;
    txn.commit().await.map_err(db_err("unlock commit"))?;
    Ok(Json(
        json!({"success": true, "newly_completed": result.rows_affected() == 1}),
    ))
}

#[derive(Deserialize)]
struct QuestRequest {
    title: Option<String>,
    title_en: Option<String>,
    description: Option<String>,
    description_en: Option<String>,
    image_url: Option<String>,
    is_published: Option<bool>,
    sort_order: Option<i32>,
    /// The word that opens the quest itself. Empty/absent on update keeps the
    /// current gate; `clear_unlock_code` removes it (quest becomes open).
    unlock_code_word: Option<String>,
    clear_unlock_code: Option<bool>,
}

#[derive(Deserialize)]
struct StageRequest {
    title: Option<String>,
    title_en: Option<String>,
    body: Option<String>,
    body_en: Option<String>,
    image_url: Option<String>,
    code_word: Option<String>,
    is_active: Option<bool>,
}

async fn admin_list(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    check_admin(&headers, &state)?;
    let rows = state.db.orm.query_all(Statement::from_string(DbBackend::Postgres,
        "SELECT q.id AS quest_id, q.title AS quest_title, q.title_en AS quest_title_en, q.description, \
                q.description_en, q.image_url AS quest_image_url, \
                q.is_published, q.sort_order, (q.unlock_code_hash <> '') AS unlock_code_configured, \
                s.id AS stage_id, s.stage_order, s.title AS stage_title, s.title_en AS stage_title_en, \
                s.body, s.body_en, s.image_url AS stage_image_url, s.is_active, \
                s.code_hash <> '' AS code_configured \
           FROM profile_quests q LEFT JOIN profile_quest_stages s ON s.quest_id = q.id \
          ORDER BY q.sort_order, q.id, s.stage_order".to_string())).await.map_err(db_err("admin list"))?;
    let mut quests: BTreeMap<(i32, i64), Value> = BTreeMap::new();
    for row in rows {
        let id = row.try_get::<i64>("", "quest_id").unwrap_or(0);
        let order = row.try_get::<i32>("", "sort_order").unwrap_or(0);
        let quest = quests.entry((order, id)).or_insert_with(|| {
            json!({
                "id": id,
                "title": row.try_get::<String>("", "quest_title").unwrap_or_default(),
                "title_en": row.try_get::<String>("", "quest_title_en").unwrap_or_default(),
                "description": row.try_get::<String>("", "description").unwrap_or_default(),
                "description_en": row.try_get::<String>("", "description_en").unwrap_or_default(),
                "image_url": row.try_get::<String>("", "quest_image_url").unwrap_or_default(),
                "is_published": row.try_get::<bool>("", "is_published").unwrap_or(false),
                "sort_order": order,
                "unlock_code_configured": row.try_get::<bool>("", "unlock_code_configured").unwrap_or(false),
                "stages": [],
            })
        });
        if let Ok(stage_id) = row.try_get::<i64>("", "stage_id") {
            if let Some(stages) = quest["stages"].as_array_mut() {
                stages.push(json!({
                    "id": stage_id,
                    "stage_order": row.try_get::<i32>("", "stage_order").unwrap_or(0),
                    "title": row.try_get::<String>("", "stage_title").unwrap_or_default(),
                    "title_en": row.try_get::<String>("", "stage_title_en").unwrap_or_default(),
                    "body": row.try_get::<String>("", "body").unwrap_or_default(),
                    "body_en": row.try_get::<String>("", "body_en").unwrap_or_default(),
                    "image_url": row.try_get::<String>("", "stage_image_url").unwrap_or_default(),
                    "is_active": row.try_get::<bool>("", "is_active").unwrap_or(true),
                    "code_configured": row.try_get::<bool>("", "code_configured").unwrap_or(false),
                }));
            }
        }
    }
    Ok(Json(
        json!({"quests": quests.into_values().collect::<Vec<_>>() }),
    ))
}

async fn admin_create_quest(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<QuestRequest>,
) -> Result<Json<Value>, StatusCode> {
    check_admin(&headers, &state)?;
    let title = required(req.title, 160)?;
    let title_en = text(req.title_en, 160)?;
    let description = text(req.description, 5000)?;
    let description_en = text(req.description_en, 5000)?;
    let image_url = text(req.image_url, 2048)?;
    validate_url(&Some(image_url.clone()))?;
    let unlock_hash = req
        .unlock_code_word
        .filter(|v| !v.trim().is_empty())
        .map(|v| code_hash(&state.config.bot_token, &v))
        .transpose()?
        .unwrap_or_default();
    let row = state.db.orm.query_one(Statement::from_sql_and_values(DbBackend::Postgres,
        "INSERT INTO profile_quests (title, title_en, description, description_en, image_url, is_published, sort_order, unlock_code_hash) \
         VALUES ($1,$2,$3,$4,$5,$6,COALESCE($7,(SELECT COALESCE(MAX(sort_order),0)+1 FROM profile_quests)),$8) RETURNING id",
        [title.into(), title_en.into(), description.into(), description_en.into(), image_url.into(), req.is_published.unwrap_or(false).into(), req.sort_order.into(), unlock_hash.into()]
    )).await.map_err(db_err("create quest"))?.ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(
        json!({"ok": true, "id": row.try_get::<i64>("", "id").unwrap_or(0)}),
    ))
}

async fn admin_update_quest(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<QuestRequest>,
) -> Result<Json<Value>, StatusCode> {
    check_admin(&headers, &state)?;
    let title = req.title.map(|v| required(Some(v), 160)).transpose()?;
    let title_en = req.title_en.map(|v| text(Some(v), 160)).transpose()?;
    let description = req.description.map(|v| text(Some(v), 5000)).transpose()?;
    let description_en = req
        .description_en
        .map(|v| text(Some(v), 5000))
        .transpose()?;
    let image_url = req.image_url.map(|v| text(Some(v), 2048)).transpose()?;
    validate_url(&image_url)?;
    // Gate precedence: an explicit clear wins, then a new word, then "leave
    // as is". An empty string in the COALESCE really does clear the gate.
    let unlock_hash = if req.clear_unlock_code.unwrap_or(false) {
        Some(String::new())
    } else {
        req.unlock_code_word
            .filter(|v| !v.trim().is_empty())
            .map(|v| code_hash(&state.config.bot_token, &v))
            .transpose()?
    };
    let result = state
        .db
        .orm
        .execute(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "UPDATE profile_quests SET title=COALESCE($1,title), title_en=COALESCE($2,title_en), \
         description=COALESCE($3,description), description_en=COALESCE($4,description_en), \
         image_url=COALESCE($5,image_url), is_published=COALESCE($6,is_published), \
         sort_order=COALESCE($7,sort_order), unlock_code_hash=COALESCE($8,unlock_code_hash), \
         updated_at=NOW() WHERE id=$9",
            [
                title.into(),
                title_en.into(),
                description.into(),
                description_en.into(),
                image_url.into(),
                req.is_published.into(),
                req.sort_order.into(),
                unlock_hash.into(),
                id.into(),
            ],
        ))
        .await
        .map_err(db_err("update quest"))?;
    if result.rows_affected() == 0 {
        return Err(StatusCode::NOT_FOUND);
    }
    Ok(Json(json!({"ok": true})))
}

async fn admin_delete_quest(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Json<Value>, StatusCode> {
    check_admin(&headers, &state)?;
    let result = state
        .db
        .orm
        .execute(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "DELETE FROM profile_quests q WHERE q.id=$1 \
             AND NOT EXISTS (SELECT 1 FROM profile_quest_progress p WHERE p.quest_id=q.id)",
            [id.into()],
        ))
        .await
        .map_err(db_err("delete quest"))?;
    if result.rows_affected() == 0 {
        // Once somebody has started, deletion would erase their memory. Hide
        // the quest instead; drafts with no progress remain freely deletable.
        return Err(StatusCode::CONFLICT);
    }
    Ok(Json(json!({"ok": true})))
}

async fn admin_create_stage(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(quest_id): Path<i64>,
    Json(req): Json<StageRequest>,
) -> Result<Json<Value>, StatusCode> {
    check_admin(&headers, &state)?;
    let title = required(req.title, 160)?;
    let title_en = text(req.title_en, 160)?;
    let body = text(req.body, 5000)?;
    let body_en = text(req.body_en, 5000)?;
    let image_url = text(req.image_url, 2048)?;
    validate_url(&Some(image_url.clone()))?;
    let code = required(req.code_word, 128)?;
    let hash = code_hash(&state.config.bot_token, &code)?;
    let row = state.db.orm.query_one(Statement::from_sql_and_values(DbBackend::Postgres,
        "INSERT INTO profile_quest_stages (quest_id,stage_order,title,title_en,body,body_en,image_url,code_hash,is_active) \
         VALUES ($1,(SELECT COALESCE(MAX(stage_order),0)+1 FROM profile_quest_stages WHERE quest_id=$1),$2,$3,$4,$5,$6,$7,$8) RETURNING id,stage_order",
        [quest_id.into(), title.into(), title_en.into(), body.into(), body_en.into(), image_url.into(), hash.into(), req.is_active.unwrap_or(true).into()]
    )).await.map_err(db_err("create stage"))?.ok_or(StatusCode::NOT_FOUND)?;
    Ok(Json(
        json!({"ok": true, "id": row.try_get::<i64>("", "id").unwrap_or(0), "stage_order": row.try_get::<i32>("", "stage_order").unwrap_or(0)}),
    ))
}

async fn admin_update_stage(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<StageRequest>,
) -> Result<Json<Value>, StatusCode> {
    check_admin(&headers, &state)?;
    let title = req.title.map(|v| required(Some(v), 160)).transpose()?;
    let title_en = req.title_en.map(|v| text(Some(v), 160)).transpose()?;
    let body = req.body.map(|v| text(Some(v), 5000)).transpose()?;
    let body_en = req.body_en.map(|v| text(Some(v), 5000)).transpose()?;
    let image_url = req.image_url.map(|v| text(Some(v), 2048)).transpose()?;
    validate_url(&image_url)?;
    let hash = req
        .code_word
        .filter(|v| !v.trim().is_empty())
        .map(|v| code_hash(&state.config.bot_token, &v))
        .transpose()?;
    let result = state
        .db
        .orm
        .execute(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "UPDATE profile_quest_stages SET title=COALESCE($1,title), title_en=COALESCE($2,title_en), \
         body=COALESCE($3,body), body_en=COALESCE($4,body_en), \
         image_url=COALESCE($5,image_url), code_hash=COALESCE($6,code_hash), \
         is_active=COALESCE($7,is_active), updated_at=NOW() WHERE id=$8",
            [
                title.into(),
                title_en.into(),
                body.into(),
                body_en.into(),
                image_url.into(),
                hash.into(),
                req.is_active.into(),
                id.into(),
            ],
        ))
        .await
        .map_err(db_err("update stage"))?;
    if result.rows_affected() == 0 {
        return Err(StatusCode::NOT_FOUND);
    }
    Ok(Json(json!({"ok": true})))
}

async fn admin_delete_stage(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Json<Value>, StatusCode> {
    check_admin(&headers, &state)?;
    let txn = state
        .db
        .orm
        .begin()
        .await
        .map_err(db_err("delete stage begin"))?;
    txn.execute(Statement::from_string(
        DbBackend::Postgres,
        "SET CONSTRAINTS uq_profile_quest_stage_order DEFERRED".to_string(),
    ))
    .await
    .map_err(db_err("delete stage defer"))?;
    let row = txn
        .query_one(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "DELETE FROM profile_quest_stages s WHERE s.id=$1 \
             AND NOT EXISTS (SELECT 1 FROM profile_quest_progress p WHERE p.stage_id=s.id) \
             RETURNING quest_id",
            [id.into()],
        ))
        .await
        .map_err(db_err("delete stage"))?;
    let Some(row) = row else {
        // Completed content is an archive, not disposable configuration.
        return Err(StatusCode::CONFLICT);
    };
    let quest_id = row
        .try_get::<i64>("", "quest_id")
        .map_err(db_err("delete stage quest"))?;
    txn.execute(Statement::from_sql_and_values(DbBackend::Postgres,
        "UPDATE profile_quest_stages s SET stage_order=v.rn FROM \
         (SELECT id,row_number() OVER (ORDER BY stage_order)::int AS rn FROM profile_quest_stages WHERE quest_id=$1) v \
         WHERE s.id=v.id AND s.stage_order<>v.rn", [quest_id.into()])).await.map_err(db_err("delete stage renumber"))?;
    txn.commit().await.map_err(db_err("delete stage commit"))?;
    Ok(Json(json!({"ok": true})))
}

#[cfg(test)]
mod tests {
    use super::{code_hash, code_matches};

    #[test]
    fn hashed_code_is_not_stored_in_plain_text_and_matches_normalised_input() {
        let hash = code_hash("secret", "  Green Dragon ").unwrap();
        assert!(!hash.contains("Green Dragon"));
        assert!(code_matches("secret", "green   dragon", &hash));
        assert!(!code_matches("secret", "green tiger", &hash));
    }
}
