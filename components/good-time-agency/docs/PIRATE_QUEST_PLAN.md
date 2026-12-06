<!-- Recovered 2026-09-21 from session 0be0f3f4 (2026-09-16). The plan was
     produced then but never written to disk; it survived only in the session
     transcript. Restored verbatim below, minus the drafting commentary. -->

# «🏴‍☠️ Пиратский квест» — Implementation Plan

## Context

Physical treasure hunt: admin defines N sequential stages at physical locations, each with a printed QR (`t.me/{bot}?start=pq_{token}`). User scans → bot /start answers with a Mini App button (`?startapp=pq_{token}`) → app opens `/pirate-quest`, auto-confirms the scan via `POST /api/pirate-quest/scan`, shows stage story/hint/map/photo, progress persists server-side per telegram_id. On completing all stages, the server issues a one-time prize code; staff redeem it via the admin panel (Participants → «Выдан») or via admin-only bot command `/prize <code>`. Russian-only content (no `_en` columns). Existing quest infrastructure (`src/api/quest.rs`, `location_quest_locations`, `treasure_hunts`) is untouched; `git stash@{0} "quest-qr-wip"` stays unpopped; `migrations/wip/077_quest_progress.sql` stays in `wip/`.

## Validation/refinement of the proposed direction

The 4-table, dedicated-module direction is sound. Refinements adopted:

1. **Reorder-safe gate.** Instead of the stash's `seq == completed + 1`, the scan gate is "the scanned stage must be the *minimum `stage_order` among active stages not yet completed by this user*". Provably equivalent when no reorder happened; degrades gracefully if admin reorders/deactivates stages mid-quest (user continues from the new lowest uncompleted stage; already-earned progress is never invalidated).
2. **`stage_order UNIQUE DEFERRABLE INITIALLY IMMEDIATE`.** Admin reorder runs a single `UPDATE ... FROM (VALUES ...)` inside a transaction with `SET CONSTRAINTS uq_pirate_quest_stages_order DEFERRED`, avoiding transient unique violations during position swaps.
3. **Prize issuance as a shared helper** (`ensure_prize`), called from both the scan endpoint *and* GET state. Idempotent via `INSERT ... ON CONFLICT (telegram_id) DO NOTHING` + re-select. Issuing on state-read covers the edge where admin deactivates remaining stages after a user already completed all then-active ones (no further scan would ever fire).
4. **Race safety (two tabs scanning the final stage).** Progress row PK `(telegram_id, stage_id)` and prize row `UNIQUE (telegram_id)` both dedupe via `ON CONFLICT DO NOTHING`; both tabs then re-SELECT the same prize row → identical code. `RETURNING code` detects the single winner for the notify/metric (no double admin ping).
5. **Entry points.** The home screen's «Приключения» section was removed at owner's request (comment at `src/ui/screens/home_screen.rs` ~1061), so the primary entry is a **Profile quick action** (verified `Link{to: Route::…}` pattern at `src/ui/screens/profile_screen.rs` ~831). A home tile is specced as an optional step to confirm with the owner.
6. **Timestamps.** `scanned_at`/`issued_at`/`redeemed_at`/`updated_at` are `TIMESTAMPTZ` written with SQL `NOW()` only (never bound params) — `tests/timestamptz_columns_are_not_bound.rs` enforces this; reads use `::text` casts to strings.

---

## 1. Migration `migrations/077_pirate_quest.sql` (exact SQL)

```sql
-- «Пиратский квест»: physical treasure hunt with N sequential stages.
-- Each stage has a printed QR (t.me/{bot}?start=pq_{token}); users scan them
-- in order; progress persists server-side per telegram_id; completing all
-- stages issues a one-time prize code redeemed by staff via the admin panel
-- or the /prize bot command.

CREATE TABLE IF NOT EXISTS pirate_quest_config (
    id                INTEGER      PRIMARY KEY DEFAULT 1 CHECK (id = 1),
    is_enabled        BOOLEAN      NOT NULL DEFAULT FALSE,
    title             TEXT         NOT NULL DEFAULT '',
    subtitle          TEXT         NOT NULL DEFAULT '',
    prize_title       TEXT         NOT NULL DEFAULT '',
    prize_description TEXT         NOT NULL DEFAULT '',
    prize_instruction TEXT         NOT NULL DEFAULT '',
    updated_at        TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
INSERT INTO pirate_quest_config (id) VALUES (1) ON CONFLICT (id) DO NOTHING;

CREATE TABLE IF NOT EXISTS pirate_quest_stages (
    id              BIGSERIAL     PRIMARY KEY,
    stage_order     INTEGER       NOT NULL,
    qr_token        TEXT          NOT NULL,
    name            TEXT          NOT NULL,
    description     TEXT          NOT NULL DEFAULT '',
    hint            TEXT          NOT NULL DEFAULT '',
    success_message TEXT          NOT NULL DEFAULT '',
    photo_url       TEXT          NOT NULL DEFAULT '',
    lat             DOUBLE PRECISION,
    lon             DOUBLE PRECISION,
    map_url         TEXT          NOT NULL DEFAULT '',
    is_active       BOOLEAN       NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_pirate_quest_stages_order UNIQUE (stage_order)
        DEFERRABLE INITIALLY IMMEDIATE,
    CONSTRAINT uq_pirate_quest_stages_token UNIQUE (qr_token)
);
CREATE INDEX IF NOT EXISTS idx_pirate_quest_stages_active_order
    ON pirate_quest_stages (stage_order) WHERE is_active;

CREATE TABLE IF NOT EXISTS pirate_quest_progress (
    telegram_id BIGINT       NOT NULL,
    stage_id    BIGINT       NOT NULL
        REFERENCES pirate_quest_stages (id) ON DELETE CASCADE,
    scanned_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    PRIMARY KEY (telegram_id, stage_id)
);
CREATE INDEX IF NOT EXISTS idx_pirate_quest_progress_telegram
    ON pirate_quest_progress (telegram_id);

CREATE TABLE IF NOT EXISTS pirate_quest_prizes (
    code        TEXT         PRIMARY KEY,
    telegram_id BIGINT       NOT NULL UNIQUE,
    issued_at   TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    redeemed_at TIMESTAMPTZ,
    redeemed_by BIGINT
);
CREATE INDEX IF NOT EXISTS idx_pirate_quest_prizes_outstanding
    ON pirate_quest_prizes (issued_at) WHERE redeemed_at IS NULL;
```

Wiring: add to `MIGRATIONS` in `src/db/mod.rs` after the `076_promo_broadcast.sql` entry:

```rust
("077_pirate_quest.sql", include_str!("../../migrations/077_pirate_quest.sql")),
```

Guard tests affected: `migration_wiring_tests` (include_str! entry required); `orphan_table_tests` (each new table name — `pirate_quest_config`, `pirate_quest_stages`, `pirate_quest_progress`, `pirate_quest_prizes` — must appear in `src/` source text; it will, throughout the new module); `schema_drift_tests` in `src/main.rs` (column literals in hand-written SQL must match this schema exactly — e.g. don't SELECT a `updated` where the column is `updated_at`).

---

## 2. File-by-file change list

### Shared (`src/trios/` — compiled by host, backend, wasm)

**`src/trios/deeplink.rs`** — extend the deep-link contract:
- `Target::PirateQuest { token: String }` — new enum variant.
- `parse()`: after the existing `garden__` branch, `if let Some(token) = payload.strip_prefix("pq_") { return (!token.is_empty()).then(|| Target::PirateQuest { token: token.to_string() }); }` (no conflict: `p_strain_`/`p_acc_`/`p_set_`/`p_tea_`/`p_event_` are matched first inside the product loop and none can begin with `pq_`).
- `payload_for()`: `Target::PirateQuest { token } => format!("pq_{token}")`.
- `destination()`: `Target::PirateQuest { .. } => "/pirate-quest".to_string()`.
- `is_miniapp_payload()` already matches by `transportable()` + payload shape → returns true automatically, which makes the bot `/start` handler answer `pq_…` with a Mini App button (existing code path in `src/bot/commands.rs` `if crate::bot::is_miniapp_start_payload(&args)` → `web_app_btn` with `build_app_url_with_start`).
- Test updates (see §8).

**`src/trios/pirate.rs`** (new, pure, host-testable):
```rust
pub const PQ_TOKEN_ALPHABET: &str = "abcdefghijkmnopqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789"; // 60 chars
pub const PRIZE_ALPHABET: &str = "ABCDEFGHJKMNPQRSTUVWXYZ23456789"; // 31 chars, no 0O1IL
pub const PQ_TOKEN_LEN: usize = 16;   // payload "pq_" + 16 = 19 ≤ MAX_START_PARAM_LEN(64)
pub const PRIZE_CODE_LEN: usize = 6;

pub fn generate_qr_token() -> String            // rand 0.8, thread_rng().gen_range
pub fn generate_prize_code() -> String          // e.g. "K7M2QP"
pub fn normalize_prize_code(raw: &str) -> Option<String>
// strip whitespace, strip optional "PQ-"/"pq-" prefix, uppercase,
// require exactly 6 chars from PRIZE_ALPHABET
pub fn extract_pq_token(raw: &str) -> Option<String>
// find "pq_" in the scanned string (may be a full t.me URL, a bare payload,
// or a bare token), take the following [A-Za-z0-9_-]+ run, cap at 64 chars
pub fn format_prize_code(code: &str) -> String  // "PQ-K7M2QP" for display
```

**`src/trios/i18n.rs`** — add `T_PQ_*` keys (~22, listed in §5) with **both** RU and EN arms (guard `every_translation_key_is_translated_in_ru_and_en`).

### DB (`src/db/`)

**`src/db/mod.rs`** — add `pub(crate) mod pirate;` + the `MIGRATIONS` entry above.

**`src/db/pirate.rs`** (new) — shared logic used by both API and bot:
```rust
pub(crate) enum RedeemOutcome {
    Redeemed   { telegram_id: i64, redeemed_at: String },
    AlreadyRedeemed { telegram_id: i64, redeemed_at: String, redeemed_by: i64 },
    NotFound,
}
pub(crate) async fn redeem_prize(
    orm: &DatabaseConnection, code: &str, redeemed_by: i64,
) -> Result<RedeemOutcome, sea_orm::DbErr>;
// UPDATE pirate_quest_prizes SET redeemed_at = NOW(), redeemed_by = $2
// WHERE code = $1 AND redeemed_at IS NULL  → rows_affected 0 ⇒
//   SELECT … WHERE code = $1  ⇒ row ? AlreadyRedeemed : NotFound
pub(crate) async fn unredeem_prize(orm, code, admin_id) -> Result<bool, DbErr>;
// UPDATE … SET redeemed_at = NULL, redeemed_by = NULL WHERE code = $1
```
Writes use `NOW()` (timestamptz guard).

### API (`src/api/`)

**`src/api/mod.rs`** — `pub mod pirate_quest;` + `.merge(pirate_quest::routes())` in `api_routes()` (`route_wiring_tests` enforces both).

**`src/api/pirate_quest.rs`** (new) — all endpoints below; user routes auth via `validate_init_data(init_data, &state.config.bot_token).ok_or(StatusCode::UNAUTHORIZED)?` + `check_not_blocked(&state, user.id).await?` (same pattern as `scan_quest_qr` in `src/api/quest.rs`); admin routes via `check_admin(&headers, &state).await?`. Queries in the house style: `Statement::from_sql_and_values(DbBackend::Postgres, "... $1 ...", [val.into()])`, `r.try_get::<T>("", "col")`, lat/lon binds cast `::float8`.

```rust
pub fn routes() -> Router<AppState>;   // merged under /api by api_routes()

async fn get_state(State, Header X-Telegram-Init-Data) -> Response;
async fn scan_qr(State, Header, Json<serde_json::Value>) -> Response;
async fn admin_get(State, Header admin) -> Response;              // config + stages
async fn admin_put_config(State, Header, Json) -> Response;
async fn admin_create_stage(State, Header, Json) -> Response;
async fn admin_update_stage(State, Header, Path<i64>, Json) -> Response;
async fn admin_delete_stage(State, Header, Path<i64>) -> Response;
async fn admin_reorder_stages(State, Header, Json) -> Response;
async fn admin_regen_token(State, Header, Path<i64>) -> Response;
async fn admin_toggle_stage(State, Header, Path<i64>, Json) -> Response;
async fn admin_participants(State, Header) -> Response;
async fn admin_redeem(State, Header, Json) -> Response;
async fn admin_unredeem(State, Header, Json) -> Response;

// helper: race-safe issuance used by scan AND get_state
async fn ensure_prize(state: &AppState, telegram_id: i64) -> Option<PrizeRow>;
```

Prize code collision: retry loop — up to 5 attempts `INSERT ... ON CONFLICT (code) DO NOTHING`; if all collide, extend one char (31^6 ≈ 887M space, practically never).

### Bot (`src/bot/`)

**`src/bot/commands.rs`** — add `Prize(String)` variant to `Command` (rename_rule snake_case → `/prize`), description "Отметить приз пиратского квеста выданным (админ)". Handler (§7).

### UI (`src/ui/`)

- **`src/ui/share.rs`** — `#[derive(Clone, Copy, ...)] pub struct PendingPirateQuest(pub Option<String>);` newtype (context Signals are keyed by type — same reason `PendingOrder` exists, its doc-comment explains it) + `pub fn parse_pirate_quest_start_param(param: &str) -> Option<String>` matching `Target::PirateQuest { token }`.
- **`src/ui/app.rs`** — provide `Signal::new(PendingPirateQuest::default())` in `App()` context; in the start_param polling loop add a branch (before the generic product fallback): on `Some(token)` set `PendingPirateQuest(Some(token))`, optionally `post_client_event(base, "pirate_quest_link_opened", "")`, and stop.
- **`src/ui/routes.rs`** — `#[route("/pirate-quest")] PirateQuest {}` + `#[component] pub fn PirateQuest() -> Element` LazyScreen wrapper (before the NotFound catch-all).
- **`src/ui/screens/pirate_quest_screen.rs`** (new) + `pub mod pirate_quest_screen; pub use pirate_quest_screen::PirateQuestScreen;` in `src/ui/screens/mod.rs` (`module_wiring_tests`).
- **`src/ui/screens/profile_screen.rs`** — quick-action `Link { to: Route::PirateQuest {} }` tile «🏴‍☠️ Пиратский квест» in the actions row (~line 831).
- **`src/ui/screens/home_screen.rs`** (optional, confirm with owner) — single tile after the categories grid.
- **`src/ui/screens/admin_screen.rs`** — `Tab::PirateQuest` variant + «🏴‍☠️ Квест» tab button + `PirateQuestTab {}` arm in `TabMount` (§6). Leave the existing hidden `#[allow(dead_code)] Quests` tab untouched.

### Metrics / notifications

**`src/metrics.rs`**:
```rust
pub fn pirate_quest_stage_scanned(is_final: bool);  // counter!("pirate_quest_stage_scanned_total", "final" => …)
pub fn pirate_quest_prize_issued();                  // counter!("pirate_quest_prize_issued_total")
pub fn pirate_quest_prize_redeemed(source: &str);    // "bot_command" | "admin_panel"
```
(reuse existing `qr_scanned(is_final)` alongside). Admin notification on prize issuance: `tokio::spawn` + `crate::util::notify_admins(&bot, &config, &html_text)` with `html_escape` on user-provided text, `parse_mode Html` — the proven pattern in `src/api/quest.rs`.

---

## 3. Endpoint JSON shapes

### User

**GET `/api/pirate-quest/state`** (init-data auth) — intro/progress snapshot, also auto-issues prize if user already completed all active stages:

```json
{
  "is_enabled": true,
  "is_configured": true,
  "title": "🏴‍☠️ Пиратский квест",
  "subtitle": "Найди 5 точек на Пхангане",
  "total_stages": 5,
  "completed_stages": 2,
  "current_stage": {
    "stage_order": 3, "name": "Тайник под пирсом",
    "description": "…", "hint": "…", "photo_url": "…",
    "lat": 9.7456, "lon": 100.0347, "map_url": "https://…"
  },
  "history": [ { "stage_order": 1, "name": "…", "scanned_at": "2026-09-16T10:00:00+00:00" } ],
  "prize": { "code": "PQ-K7M2QP", "prize_title": "3 грамма + футболка",
             "prize_description": "…", "prize_instruction": "Покажи код бармену",
             "redeemed": false }
}
```
`current_stage`/`prize` null when not applicable; `is_configured:false` when zero active stages; timestamps serialized from `::text` casts.

**POST `/api/pirate-quest/scan`** (init-data auth, body `{ "qr": "<raw scanned string or token>" }`):

Success (incl. idempotent re-scan):
```json
{ "success": true, "already_scanned": false, "stage_order": 3, "stage_name": "…",
  "success_message": "Отлично! Следующая точка ждёт…",
  "completed_stages": 3, "total_stages": 5, "quest_completed": false,
  "prize": null,
  "next_stage": { "stage_order": 4, "name": "…", "hint": "…", "lat": …, "lon": …, "map_url": "…" } }
```
Refusals (HTTP 200, business errors in-band — same convention as the stash/quest endpoints):
```json
{ "success": false, "error": "wrong_order", "message": "Сначала найдите точку №2",
  "completed_stages": 1, "total_stages": 5, "expected_stage_order": 2 }
{ "success": false, "error": "invalid_token", "message": "QR не распознан" }
{ "success": false, "error": "quest_disabled", "message": "Квест временно закрыт" }
{ "success": false, "error": "not_configured", "message": "Квест ещё готовится" }
```
HTTP 401 unauthenticated, 403 blocked, 400 malformed body.

### Admin (X-Admin-Token / X-Admin-Telegram-Id headers, `check_admin`)

- **GET `/api/pirate-quest/admin`** → `{ config: {…}, stages: [ { id, stage_order, name, description, hint, success_message, photo_url, lat, lon, map_url, is_active, qr_token, deep_link } ] }` — `deep_link` built server-side: `format!("https://t.me/{}?start=pq_{}", state.config.bot_username, qr_token)`.
- **PUT `/api/pirate-quest/admin/config`** body `{ title, subtitle, prize_title, prize_description, prize_instruction, is_enabled }` → `{ ok: true }` (single-row `UPDATE … WHERE id = 1 … , updated_at = NOW()`).
- **POST `/api/pirate-quest/admin/stages`** body stage fields (+optional explicit `stage_order`, default = MAX+1; server generates `qr_token`) → `{ ok: true, id, qr_token, deep_link }`.
- **PUT `/api/pirate-quest/admin/stages/:id`** body any subset of text/lat/lon/map_url/photo_url → `{ ok: true }`.
- **DELETE `/api/pirate-quest/admin/stages/:id`** → `{ ok: true }` (CASCADE removes that stage's progress rows; then renumber `stage_order` to 1..N over remaining).
- **PUT `/api/pirate-quest/admin/stages/reorder`** body `{ "order": [17, 3, 42] }` (stage ids in desired order) → `{ ok: true }`; transaction: `SET CONSTRAINTS uq_pirate_quest_stages_order DEFERRED` + single `UPDATE pirate_quest_stages s SET stage_order = v.ord FROM (VALUES ($1,1),($2,2),…) AS v(id, ord) WHERE s.id = v.id::bigint` — array bind, values built with `Statement::from_sql_and_values` or a dynamically assembled `VALUES` list (both lat/lon and int binds in house style).
- **POST `/api/pirate-quest/admin/stages/:id/regen-token`** → `{ ok: true, qr_token, deep_link }` (new 16-char token; old printed QR now resolves to `invalid_token`).
- **PUT `/api/pirate-quest/admin/stages/:id/active`** body `{ "is_active": false }` → `{ ok: true }`.
- **GET `/api/pirate-quest/admin/participants`** → `{ participants: [ { telegram_id, first_name, username, completed, total, last_scan, prize_code, redeemed, redeemed_at, redeemed_by } ] }` —
  ```sql
  SELECT p.telegram_id, MAX(u.first_name) AS first_name, MAX(u.username) AS username,
         COUNT(DISTINCT CASE WHEN s.is_active THEN p.stage_id END) AS completed,
         (SELECT count(*) FROM pirate_quest_stages WHERE is_active) AS total,
         to_char(MAX(p.scanned_at) AT TIME ZONE 'UTC','YYYY-MM-DD"T"HH24:MI:SS"Z"') AS last_scan,
         pr.code AS prize_code,
         to_char(pr.redeemed_at AT TIME ZONE 'UTC','YYYY-MM-DD"T"HH24:MI:SS"Z"') AS redeemed_at,
         pr.redeemed_by
  FROM pirate_quest_progress p
  JOIN pirate_quest_stages s ON s.id = p.stage_id
  LEFT JOIN user_languages u ON u.telegram_id = p.telegram_id
  LEFT JOIN pirate_quest_prizes pr ON pr.telegram_id = p.telegram_id
  GROUP BY p.telegram_id, pr.code, pr.redeemed_at, pr.redeemed_by
  ORDER BY MAX(p.scanned_at) DESC LIMIT 200
  ```
- **PUT `/api/pirate-quest/admin/prizes/redeem`** body `{ "code": "PQ-K7M2QP" }` → `{ ok: true, telegram_id, already_redeemed: false }` (or `already_redeemed: true` with prior info) — calls `db::pirate::redeem_prize`, fires `pirate_quest_prize_redeemed("admin_panel")`.
- **PUT `/api/pirate-quest/admin/prizes/unredeem`** body `{ "code": … }` → `{ ok: true }` (mistaken redemption undo).

---

## 4. Scan endpoint algorithm (exact)

```
POST /api/pirate-quest/scan(body.qr)
1. auth        user = validate_init_data(...)?; check_not_blocked(state, user.id).await?;
2. body        raw = body["qr"].as_str() (or "qr_token"), trimmed, 1..=500 chars, else 400.
3. normalize   token = trios::pirate::extract_pq_token(&raw)
              else → 200 {success:false, error:"invalid_token"}.
4. config      SELECT is_enabled FROM pirate_quest_config WHERE id = 1
              (default false on error) — if !is_enabled → {"quest_disabled"}.
5. resolve     SELECT id, stage_order, name, success_message, is_active
              FROM pirate_quest_stages WHERE qr_token = $1
              none | !is_active → {"invalid_token"}   (regenerated/old prints land here).
6. context     one query:
              SELECT (SELECT count(*) FROM pirate_quest_stages WHERE is_active) AS total,
                     (SELECT count(*) FROM pirate_quest_progress p
                       JOIN pirate_quest_stages s ON s.id = p.stage_id
                       WHERE p.telegram_id = $1 AND s.is_active)              AS completed,
                     EXISTS(SELECT 1 FROM pirate_quest_progress
                            WHERE telegram_id = $1 AND stage_id = $2)         AS already
              total == 0 → {"not_configured"}.
7. idempotent  if already → skip to step 10 with success:true, already_scanned:true
              (progress counted from `completed`; prize lookup if completed >= total).
8. ORDER GATE  next_expected = SELECT MIN(s.stage_order) FROM pirate_quest_stages s
                  WHERE s.is_active
                    AND NOT EXISTS (SELECT 1 FROM pirate_quest_progress
                                    WHERE telegram_id = $1 AND stage_id = s.id)
              if stage.stage_order != next_expected
                → 200 {success:false, error:"wrong_order",
                       message: "Сначала найдите точку №{next_expected}",
                       expected_stage_order: next_expected, completed, total}
9. record      INSERT INTO pirate_quest_progress (telegram_id, stage_id)
              VALUES ($1, $2) ON CONFLICT (telegram_id, stage_id) DO NOTHING
              (PK dedupes the two-tabs-same-stage race), then re-SELECT
              completed (accurate under concurrency), completed++ equivalent.
10. prize      if completed >= total:
                  code ← ensure_prize(state, telegram_id):
                    up to 5× { c = generate_prize_code();
                               INSERT INTO pirate_quest_prizes (code, telegram_id)
                               VALUES (c, $1) ON CONFLICT (telegram_id) DO NOTHING
                               RETURNING code }  — RETURNING row = this call won
                    then SELECT code, redeemed_at FROM pirate_quest_prizes
                           WHERE telegram_id = $1   (both tabs converge on one code)
                  if this call inserted (RETURNING Some): metrics
                    pirate_quest_prize_issued() + qr_scanned(true) +
                    tokio::spawn(notify_admins("🏆 {html name/id} прошёл пиратский квест,
                    код {code}")) with html_escape.
                else metrics pirate_quest_stage_scanned(false).
11. next       next_stage = MIN active stage_order not completed (null when done).
12. respond    success payload (§3), quest_completed = completed >= total.
```

Why min-uncompleted instead of `seq == completed+1` (stash formula): identical outcome in the no-reorder case, but if admin reorders or deactivates a pending stage mid-quest, `completed+1` points at the wrong row while `MIN(not completed)` always points at the true next stage. Deleting a *completed* stage shrinks `total` and `completed` symmetrically (CASCADE), so the invariant `completed ≤ total` holds.

---

## 5. Frontend: screen structure + deep-link wiring

**Route chain**: printed QR → `t.me/{bot}?start=pq_{token}` → bot `/start` (existing `is_miniapp_start_payload` → `web_app_btn`, works automatically once `Target::PirateQuest` is transportable) → MiniApp opens with `startapp=pq_{token}` → `src/ui/app.rs` poll loop reads `TelegramApp::init().start_param()`, new branch calls `parse_pirate_quest_start_param` → sets `PendingPirateQuest(Some(token))` → **`HomeScreen`** effect (add alongside existing pending-signal watchers ~line 420–470): `if pending_pq.read().0.is_some() { nav.push(Route::PirateQuest {}); }` — **without clearing the signal** — → **`PirateQuestScreen`** mounts and *claims* the token (read + immediately set `None`) in a `use_effect`, then auto-`POST`s `/api/pirate-quest/scan` with it. This fixes the two historical bugs in one shape: the Garden "resolved but never navigated" bug (explicit `nav.push`) and the clear/read race (claim-on-arrival). Also extend the app.rs poll loop's early-exit condition with `|| pending_pq.read().0.is_some()` so a repeated open re-triggers correctly.

**`PirateQuestScreen`** (LazyScreen wrapper → `PirateQuestInner`), signals `state: Signal<Option<PqState>>`, `scan_result: Signal<ScanResult>`, `busy`/`error`:

- header: back button (`aria-label`, 44px target), `state.title` or `T_PQ_DEFAULT_TITLE`, subtitle.
- **progress stepper**: `completed/total` segments 1..N (`T_PQ_STAGE_OF` via `tf`), done/current/locked colors — styling modeled on `src/ui/game/quest.rs` checkpoints.
- **intro view** (`completed == 0` or `is_configured == false`): title/subtitle, `T_PQ_START_CTA`, prize teaser (`prize_title`).
- **current-stage card**: name, `description`, optional `img { src: photo_url, alt: name }` (img-alt guard), collapsible hint (`T_PQ_HINT_SHOW`/`HIDE`), map button → `map_url` or fallback `https://www.google.com/maps?q={lat},{lon}` via `window.open_with_url_and_target(url, "_blank")`.
- **scan button**: copies the proven mechanism from `src/ui/game/quest.rs` — eval JS registering a one-shot `qrTextReceived` handler writing `window.__woody_qr` + `closeScanQrPopup` + offEvent cleanup; Rust polls `eval("window.__woody_qr || ''")` up to 120×500 ms via `gloo_timers::future::TimeoutFuture`; token capped 200 chars; then `crate::ui::api::http::post_json_authed(url, init_data, body)`. Scanner availability pre-check (WebApp method unsupported → hide button, show `T_PQ_SCAN_UNAVAILABLE` with the "scan with phone camera" instruction — camera QR deep link is the primary path anyway; desktop-safe).
- **scan feedback**: success view with `success_message`, idempotent re-scan → friendly "already scanned" note; `wrong_order` → server message; `invalid_token` → `T_PQ_INVALID_QR`; errors → `T_PQ_ERROR_PREFIX` + detail.
- **completion view** (`quest_completed`): `T_PQ_COMPLETED_HEADER`, big prize code `PQ-XXXXXX`, copy-to-clipboard button (profile-screen pattern), `prize_title/description/instruction`, `redeemed` flag → «Приз получен 🎉» state.

All text nodes render DB content as plain rsx text (no `dangerous_inner_html`) — XSS-safe. Icon-only buttons get `aria-label`s; interactive targets ≥44px; only classes already in `styles/main.css` or inline styles (css_class guard).

**i18n keys** (RU + EN arms): `T_PQ_NAV`, `T_PQ_DEFAULT_TITLE`, `T_PQ_DEFAULT_SUBTITLE`, `T_PQ_START_CTA`, `T_PQ_CONTINUE_CTA`, `T_PQ_STAGE_OF`, `T_PQ_HINT_SHOW`, `T_PQ_HINT_HIDE`, `T_PQ_MAP`, `T_PQ_SCAN_CTA`, `T_PQ_SCAN_UNAVAILABLE`, `T_PQ_INVALID_QR`, `T_PQ_BAD_RESPONSE`, `T_PQ_ERROR_PREFIX`, `T_PQ_DISABLED`, `T_PQ_NOT_CONFIGURED`, `T_PQ_COMPLETED_HEADER`, `T_PQ_PRIZE_CODE_LABEL`, `T_PQ_COPY`, `T_PQ_COPIED`, `T_PQ_NEXT`, `T_PQ_ALREADY_SCANNED`.

---

## 6. Admin tab structure

In `src/ui/screens/admin_screen.rs`: `Tab::PirateQuest` variant, «🏴‍☠️ Квест» button in the tab row (~742–781), `PirateQuestTab {}` arm in the `TabMount` lazy match (~792). Reuse `FormCard`, `ItemRow`, `Modal`, `DeleteConfirmModal`, `push_toast`, `upload_file("image/*")`, `HTTP_CLIENT` with `X-Admin-Token`/`X-Admin-Telegram-Id` headers. Four sections (sub-tab or stacked):

1. **Настройки** — `FormCard`: title, subtitle, prize_title, prize_description, prize_instruction inputs; «Включить/Выключить квест» toggle button (confirm modal for disable: «Играющие не смогут сканировать»); Сохранить → PUT config.
2. **Точки** — ordered stage list; each `ItemRow` shows `№{stage_order} name` + status dot; kebab actions: ✏️ edit (Modal form: name/description/hint/success_message/lat/lon/map_url + photo upload button via `upload_file`), 📋 QR (Modal: QR rendered client-side — `QrCode::new(deep_link.as_bytes())` → `svg::Color` render → `base64` `data:image/svg+xml` — pattern at `profile_screen.rs` ~649; copy-link button; 🔄 «Перевыпустить QR» with confirm «Старые QR перестанут работать» → POST regen-token), ⬆️/⬇️ move (rebuild order array → PUT reorder), 👁️ activate/deactivate toggle, 🗑️ delete (`DeleteConfirmModal` — warning «Прогресс игроков по этой точке будет удалён»). «+ Добавить точку» `FormCard` at the bottom (POST stage; then open QR modal for printing).
3. **Участники** — participants list: telegram_id, name/username, `completed/total`, last_scan, prize code chip (copy), status: ⬜ not finished / 🎟️ code outstanding / ✅ redeemed (+ date, redeemed_by); button «Отметить выданным» → PUT redeem (disabled when already redeemed), «Отменить выдачу» for redeemed.
4. (QR printing = open the stage QR modal and use the browser print/screenshot; `deep_link` shown as text for copy.)

---

## 7. `/prize` bot command

`src/bot/commands.rs`: `Prize(String)` variant (snake_case rename → `/prize`; payload = everything after the command). Handler:

```
1. if !config.admin_ids.contains(&user_id) { return Ok(()); }   // silent, like /unblock
2. code = trios::pirate::normalize_prize_code(&args)
   else reply "❌ Использование: /prize PQ-XXXXXX" (plain text).
3. match db::pirate::redeem_prize(&db.orm, &code, user_id).await {
     Redeemed{telegram_id, redeemed_at} →
       metrics::pirate_quest_prize_redeemed("bot_command");
       reply Html: "✅ Приз PQ-… выдан\n👤 {telegram_id}\n🕐 {redeemed_at}"
     AlreadyRedeemed{telegram_id, redeemed_at, redeemed_by} →
       "ℹ️ Код PQ-… уже выдан {redeemed_at} (админ {redeemed_by})"
     NotFound → "❌ Код не найден"
     Err → "❌ Ошибка БД, попробуйте позже"
   }
```
`redeemed_by` records the admin's telegram_id in both redemption paths (bot + panel), giving one audit trail.

---

## 8. Test plan

**Host unit tests (fast, no DB):**
- `src/trios/pirate.rs`: `extract_pq_token` accepts full `https://t.me/woodyweedbot?start=pq_abc123`, bare `pq_abc123`, bare `abc123` (only when preceded by `pq_` in the string — bare `abc123` alone is NOT accepted; fix: bare-token case applies only when the raw string is exactly a token run — spec: accept URL and payload forms, plus a bare token only if it's the entire trimmed input), rejects `pq_`, empty, garbage; `normalize_prize_code` handles "pq-k7m2qp", " K7M2QP ", "PQK7M2QP" (no dash → reject), lowercase; alphabet/length checks; `generate_*` charset conformance.
- `src/trios/deeplink.rs` test updates: `every_target_survives_being_built_and_read_back` — push `Target::PirateQuest` targets, bump `assert_eq!(targets.len(), …)` 33→34; `the_wire_shapes_are_exactly_what_the_app_writes` — add `(Target::PirateQuest{token:"abc7".into()}, "pq_abc7")` (count 7→8); `every_target_names_a_screen_that_is_not_the_home_screen` — add the variant (destination `/pirate-quest` ≠ `/`); `a_prefix_with_no_id_opens_nothing…` — add `parse("pq_").is_none()`; the bot/app contract test — add `"pq_abc7"` to the miniapp list.
- `src/api/pirate_quest.rs` validators (pure fns for body parsing/limits) mirroring quest.rs unit-test style.
- `src/metrics.rs`: `pirate_quest_*` smoke tests (existing `test_qr_scanned_does_not_panic` pattern).

**Guard tests that must stay green (they fire automatically):** `migration_wiring_tests` + `run_migrations` (077 wired), `orphan_table_tests` (4 table names appear in src), `route_wiring_tests` (`pub mod pirate_quest;` + `.merge`), `module_wiring_tests` (screens/mod.rs), i18n RU+EN completeness, css_class/aria-label/44px-touch-target/img-alt tests, `timestamptz_columns_are_not_bound` (NOW()-only writes), `schema_drift_tests` (column literals match migration), `limit_clamp_audit` if any LIMITs added to src/db — clamp them.

**Integration tests (`tests/integration_pirate_quest.rs`, `#[ignore]` + DATABASE_URL, `common::make_app()`, `tower::ServiceExt::oneshot`, `generate_admin_token("test_password","dummy_test_token")`, `X-Admin-Token` header):**
1. admin creates 3 stages (order enforced, tokens distinct) → GET admin shows deep_links;
2. user GET state → intro, 0/3;
3. scan stage 2 → `wrong_order` (expected 1);
4. scan stage 1 → success 1/3; re-scan stage 1 → `already_scanned`;
5. scan stage 3 → `wrong_order` (expected 2); scan stage 2 → 2/3; scan stage 3 → 3/3 + prize code present, quest_completed;
6. scan final from "two tabs" (two concurrent POSTs) → both responses carry the SAME code, one `pirate_quest_prize_issued` (verify single row in DB);
7. config disabled → scan → `quest_disabled`;
8. regen token on stage 2 → scan with old token → `invalid_token`;
9. admin redeem → `{ok, telegram_id}`; redeem again → `already_redeemed`; unredeem → null redeemed_at;
10. deactivate stage 3 → GET state total=2; delete stage 2 (completed) → totals recompute, gate still passes;
11. reorder mid-quest: user at 1/3, reorder [C,A,B] → next expected = C's new min order, scan C → success (the min-gate property);
12. user re-GET state after completion via deactivation path (completed all active without final scan) → prize auto-issued.

**Bot:** `/prize` flow against a test DB (admin happy path, non-admin silent, bad code) — host `#[cfg(feature = "backend")]` unit tests around `redeem_prize` + command text formatting; manual smoke with the real bot.

**Wasm/browser smoke:** `trunk build`, open MiniApp, verify deep link → `/pirate-quest` navigation, scanner popup (mobile Telegram), profile quick action, admin tab CRUD round-trip, 0 console errors.

---

## 9. Risks & edge cases

1. **Reorder mid-quest** — min-uncompleted gate handles; validated by test 11.
2. **Delete a completed stage** — CASCADE drops those progress rows; `total` and `completed` shrink in lockstep; a user at N/N keeps their prize (prize row is independent). Never re-issues (telegram_id UNIQUE).
3. **Quest disabled at stage N** — all scans → `quest_disabled`; GET state still renders progress + prize if earned (read path isn't gated on `is_enabled`, so a finisher can still retrieve the code after the quest closes).
4. **Token regen** — old prints → `invalid_token`; user progress untouched; admin reprint via QR modal. Mid-quest regen of the *next* stage is safe (gate is order-based, not token-based).
5. **Prize collisions** — 31^6 space, 5-attempt retry, then length escalation; `ON CONFLICT (code) DO NOTHING` keeps the loop lock-free.
6. **N dynamic** — nothing hardcodes 5; stepper/total/gate all derive from active stages; adding a stage after finishers exist → finishers' `completed < total` again → they can continue (prize already issued stays).
7. **Desktop / no `showScanQrPopup`** — availability pre-check hides the button, shows the fallback instruction (phone camera QR is the primary UX; deep links don't depend on the scanner).
8. **Photo-less stages** — all media fields optional; conditional render.
9. **Empty stage list** — `is_configured:false` intro («Квест ещё готовится»); scan → `not_configured`.
10. **Two-tabs final scan race** — PK + UNIQUE + `ON CONFLICT DO NOTHING` + re-SELECT; `RETURNING` winner only notifies once.
11. **Blocked users** — 403 from `check_not_blocked` on both user endpoints.
12. **Deep-link limits** — payload 19 chars < 64 `MAX_START_PARAM_LEN`; charset already enforced by `transportable()`.
13. **TIMESTAMPTZ** — all writes via `NOW()`; reads via `::text`/`to_char`; guard test passes by construction.
14. **XSS / injection** — raw SQL uses binds everywhere; rsx renders text nodes; notify messages `html_escape`d.
15. **Bot spam** — `/prize` silent for non-admins (no oracle for code guessing); rate is irrelevant (code space).
16. **Coexistence** — old quest endpoints (`/api/quest/*`, `/quest-places`, `/treasure-hunts`), `stash@{0}` and `migrations/wip/077_quest_progress.sql` untouched; new tables don't collide (`pirate_quest_*` prefix).

---

## 10. Sequencing (each step compiles, tests green, shippable)

1. **Step A — contract + shared logic**: `trios/deeplink.rs` (`Target::PirateQuest` + test updates), `trios/pirate.rs`, i18n keys, metrics fns. Host `cargo test --features backend` green. Shippable alone: the only behavior change is the bot answering `pq_` links with a MiniApp button that lands on Home (app.rs branch not yet present) — harmless.
2. **Step B — schema + backend**: `migrations/077_pirate_quest.sql` + `db/mod.rs` wiring, `db/pirate.rs`, `api/pirate_quest.rs`, `api/mod.rs` wiring, notify. Verify: migrations run; curl the endpoints with a minted admin token; unit + guard tests. Shippable alone (no UI yet).
3. **Step C — bot `/prize`**: `bot/commands.rs` variant + handler using `db::pirate::redeem_prize`. Testable from Telegram immediately after B.
4. **Step D — user frontend**: `ui/share.rs` newtype + parser, `ui/app.rs` branch, `ui/routes.rs` route, `pirate_quest_screen.rs` (+ mod.rs), profile quick action (home tile only after owner confirms). `trunk build`, browser smoke on mobile Telegram.
5. **Step E — admin tab**: `Tab::PirateQuest` + `PirateQuestTab`. Smoke the full loop: create stages → print QRs → play → redeem.
6. **Step F — integration tests + polish**: `tests/integration_pirate_quest.rs` cases 1–12, docs/README note, final `cargo clippy --features backend -- -D warnings` + `cargo test --features backend`.

---

### Critical Files for Implementation

- /Users/playra/woody-weed-bot/src/trios/deeplink.rs
- /Users/playra/woody-weed-bot/src/api/pirate_quest.rs (new; wired via /Users/playra/woody-weed-bot/src/api/mod.rs and /Users/playra/woody-weed-bot/src/db/mod.rs)
- /Users/playra/woody-weed-bot/src/ui/screens/pirate_quest_screen.rs (new; wired via /Users/playra/woody-weed-bot/src/ui/routes.rs and /Users/playra/woody-weed-bot/src/ui/app.rs)
- /Users/playra/woody-weed-bot/src/ui/screens/admin_screen.rs
- /Users/playra/woody-weed-bot/src/bot/commands.rs
