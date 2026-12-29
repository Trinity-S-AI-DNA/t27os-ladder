# t27os-ladder

One home for the T27 Ladder operations record and the consolidated T27-OS
agent work: ladder, ECSM lane, GPU-migrate lane, browser-agent,
good-time-agency, t27-mcp and the reels MCP server.

Canonical repository (GitHub: `gHashTag/t27os-ladder`). Pushing and merging
require owner GO per `AGENTS.md`. Created 2026-12-06. Operating law: AGENTS.md
(GODMODE ON, GO list included).

## OpenTrace — trace proxy and dashboard (требует поиска реализации)

OpenTrace ожидается как внешний сервер, не входящий в этот репозиторий. По данным кода:

| Port | Service | Источник |
|------|---------|----------|
| `4000` | OpenTrace API | `servers/ladder_reallm_head.py`, `scripts/up.sh` |
| `8080` | OpenTrace UI dashboard | упомянут в документации, не найден в репо |
| `~/.trace/trace.db` | Trace DB | `servers/ladder_reallm_head.py` |

**Статус:** реализация OpenTrace не найдена ни в `servers/`, ни в `components/`, ни в `~/t27` (проверено агентом). Перед запуском `make up` необходимо:
1. Найти OpenTrace-сервер (в T27OS.app, в `~/t27`, или в другом репозитории).
2. Положить его в `servers/opentrace` или запустить отдельно на `127.0.0.1:4000`.
3. Убедиться, что `curl http://127.0.0.1:4000/` отвечает.

Все сервисы слушают только на `127.0.0.1` (loopback only).

### Порты (loopback 127.0.0.1 только)

| Port | Service |
|------|---------|
| `4000` | OpenTrace API (не найден в репо) |
| `3131` | ladder-native |
| `3133` | ladder head (NVIDIA → Zen → RealLM) |
| `3134` | ladder buffer |
| `3135` | watchdog |

### Make targets

| Target | Command | What it does |
|--------|---------|--------------|
| `make help` | `make help` | Print all available targets |
| `make release-check` | `make release-check` | Приёмочный тест: .t27 specs, vault, ladder-native, серверы |
| `make up` | `make up` | Запуск сервисов (требует OpenTrace на :4000) |
| `make down` | `make down` | Остановка сервисов по PID-файлам |
| `make health` | `make health` | `curl /health` на каждый сервис |

### Полная последовательность запуска

```bash
# 1. Найти и запустить OpenTrace на 127.0.0.1:4000 (требуется поиск реализации)
# 2. Подготовить vault-файл: ~/.t27-vault/llm.env (права 0600)
# 3. Запустить все сервисы
make up

# 4. Проверить здоровье
make health

# 5. Остановить всё
make down
```

`down.sh` проверяет имя процесса перед `kill` — никогда не завершит unrelated процесс.

**Важно:** `make up` не стартует, если OpenTrace не отвечает на `:4000`. Реализация OpenTrace должна быть найдена и размещена в `servers/opentrace` или запущена отдельно до вызова `make up`.

## Current Status (2026-12-18)

| Component | Status | Details |
|---|---|---|
| **Ladder Health** | ✅ Operational | `curl http://127.0.0.1:3131/health` — 4 rungs, nvidia+zai wired |
| **Z.ai Keys** | ✅ 7/7 working | 6 new keys (ZAI_KEY_1..6) + DSH_ZAI_KEY, all HTTP 200 on `glm-4.5-flash` |
| **RealLM head chain** | ✅ Live (2026-12-19) | Owner-hosted free rung `https://reallm.reactotron.ru/v1` (model `swift15-xxs`, 204,800 in / 8,192 out) as head on `127.0.0.1:3133` via `components/ladder/config/ladder-reallm-head.mjs`. Chain: NVIDIA → OpenCode Zen → RealLM. NVIDIA and Zen called directly; RealLM through OpenTrace `:4000/v1` for tracing. Agents identified by `X-Trace-Agent`. Fallback `ladder-buffer:3134 -> ladder-native:3131`. `ladder-native` untouched (same PID 789, SHA256 `d6e90ddb...`). Key in Keychain `ai.t27.os/reallm` (value never in a file or log). Evidence: `evidence/reallm-swift15-access-2026-12-18.md`, `evidence/ladder-reallm-head-2026-12-19.md` |
| **VPS Sync** | ✅ Complete | `/opt/good-time-agency/.env` updated with 6 Z.ai keys, service ready |
| **SSH Access** | ✅ Working | `root@130.17.9.230` port 22 confirmed, exit status 0 |
| **Archives** | ✅ Encrypted | 4 plaintext archives encrypted with age (Argon2id, key: `age1jc7u0k5l9ppmvjgnt9z4aum6nvyhtmamyzyplcxfwswdhepkx5zq6ftnsu`), verified by SHA256, plaintext deleted |

### Z.ai Key Rotation Summary

- **Endpoint:** `https://open.bigmodel.cn/api/paas/v4/chat/completions`
- **Working keys (6 new + 1 existing):**

- **Endpoint 1 (primary):** `http://localhost:4000/api/coding/paas/v4/chat/completions` (Coding Plan quota, quota may be exhausted, 429 possible)
  - `ZAI_KEY_1` — glm-4.5-flash ✅
  - `ZAI_KEY_2` — glm-4.5-flash + glm-4.7-flash ✅
  - `ZAI_KEY_3` — glm-4.5-flash ✅
  - `ZAI_KEY_4` — glm-4.5-flash ✅
  - `ZAI_KEY_5` — glm-4.5-flash ✅
  - `ZAI_KEY_6` — glm-4.5-flash + glm-4.7-flash ✅
  - `DSH_ZAI_KEY` — existing — glm-4.5-flash ✅
- **Ladder config:** 7 keys loaded in zai rung, `probe: ok`, `wired: true`
- **Models tested:** `glm-4.5-flash` (all 7), `glm-4.7-flash` (keys 2, 6), `glm-5.3-flash` (via ladder auto)

### RealLM Additional Model (2026-12-18)

- **Endpoint:** `https://reallm.reactotron.ru/v1` (OpenAI-compatible), UI at `https://reallm.reactotron.ru`
- **Model:** `swift15-xxs` — max input 204,800 tokens, max output 8,192 tokens (from `/v1/models`)
- **Auth:** Bearer key held as `REAL_LM_API_KEY` (env var / secret file name only; value never committed)
- **Verified:** `GET /v1/models` HTTP 200; `POST /v1/chat/completions` HTTP 200 (smoke prompt "ping")
- **Wired:** OpenCode global config (provider `reallm`, model `reallm/swift15-xxs`) and Hermes (`providers.reallm`, `key_env: REAL_LM_API_KEY`) on host `playra`; not a default, an additional selectable model
- **Evidence:** `evidence/reallm-swift15-access-2026-12-18.md`

#### RealLM head chain — ordered provider chain via OpenTrace (2026-12-19)

`components/ladder/config/ladder-reallm-head.mjs` — loopback head proxy on `127.0.0.1:3133` that walks providers in order:

1. **NVIDIA** `https://integrate.api.nvidia.com/v1/chat/completions` (key `ai.t27.os/nvidia`, Keychain)
2. **OpenCode Zen** `https://opencode.ai/zen/v1/chat/completions` (called directly, not local Ollama)
3. **RealLM** `https://reallm.reactotron.ru/v1/chat/completions` (key `ai.t27.os/reallm`, Keychain)

All three are reached **through OpenTrace** on `http://127.0.0.1:4000/v1` (routes: `/v1/nvidia/*`, `/v1/zen/*`, default → reallm). OpenTrace records every call to `~/.trace/trace.db` (bodies redacted via `redact_fields = ["messages"]`) and exposes the [OpenTrace UI](http://localhost:8080/). Agents identify themselves with the `X-Trace-Agent` header (OpenCode and DSH already set it).

When all three refuse, the untouched request falls back to `ladder-buffer:3134 -> ladder-native:3131`. Circuit breaker opens for 60 s after 2 consecutive refusals; concurrency cap 4 in-flight RealLM calls.

**Head:** `ai.t27.ladder-reallm` (launchd, `KeepAlive: true`), log `~/.t27os/ladder-reallm.log`. Rollback: `launchctl bootout .../ai.t27.ladder-reallm`, restore `ai.t27.ladder-buffer.plist` from `~/.t27os/backups/2026-12-19-reallm-head/`, bootstrap `ai.t27.ladder-buffer` back on `:3133`.

### AI Provider Configuration

- **Provider order (fallback chain):** Grok → GLM → DeepSeek → OpenAI → OpenRouter → Anthropic → NVIDIA
- **Required env vars:** `GROK_API_KEY`, `OPENAI_API_KEY`, `GLM_API_KEY`, `DEEPSEEK_API_KEY`, `OPENROUTER_API_KEY`, `ANTHROPIC_API_KEY`, `NVIDIA_API_KEY`
- **Additional optional vars:** `REPLICATE_API_KEY`, `FAL_KEY`
- **Usage:** Set at minimum one AI provider key to enable AI features
- **Config locations:** 
  - `.env.template` and `.env.example`
  - Railway service variables (prod) or local `.env` (dev)
  - GitHub Secrets for w3070 deployment

### VPS Integration

- **Target:** `/opt/good-time-agency/.env` (permissions 600, owner 501:staff)
- **Keys added:** 6 Z.ai keys with comments (email + glm-4.7-flash notes)
- **Services:** `good-time-agency.service`, `999-multibots.service`, `goodtime-hermes.service` all active
- **NVIDIA key:** Preserved (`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`)

## Layout

| Path | What it is |
|---|---|
| `ledger/KNOWN_GOOD.md` | The ladder rollback-chain ledger, with the 2026-12-06 addendum (live-binary drift finding) and **2026-12-14 Z.ai rotation addendum** |
| `ledger/t27os-ladder-512k-caps.md` | The canonical known-good release note (updated 2026-12-06) |
| `releases/t27os-ladder-512k-caps/ladder-native` | The pinned release binary, sha256 `905266dbb73bcd93...` |
| `releases/CHAIN_SHA256SUMS` | sha256 of every live and `prev-*` binary in `~/.t27os/bin` |
| `evidence/ladder-smoke-2026-11-22.txt` | The swap-by-swap smoke evidence behind the ledger |
| `evidence/zai-keys-audit-2026-12-13.md` | **NEW**: Independent audit of 7 Z.ai keys with HTTP 200 evidence |
| `evidence/reallm-swift15-access-2026-12-18.md` | **NEW**: RealLM `swift15-xxs` access verification (HTTP 200 evidence, wiring map) |
| `evidence/ladder-reallm-head-2026-12-19.md` | **NEW**: RealLM live as ladder head rung on `playom` (`:3133` head proxy, fallback `:3134` buffer -> `:3131` native) |
| `evidence/vps-sync-2026-12-13.log` | **NEW**: SSH and VPS .env update log |
| `docs/CONSOLIDATION.md` | Provenance map: what came from where, how, and what stayed home |
| `components/ladder-build-2026-12-13/` | The 2026-12-13 local build (M5 evidence, b1 RTL/specs, hardware photos, SETUP_GUIDE), folded in from the duplicate `t27-ladder`/`t27-local-build` repos |
| `components/` | Read-only snapshots of the consolidated work streams |

The pinned baseline checks ran from an untracked local script
(`tests/regression.mjs`, gitignored): authored code in the t27 family is
`.t27` only (only-t27 law), so no hand-written JS lives in this repository.
The `.t27` regression lane (`specs/t27os/ladder_caps_regression.t27` in
`~/t27`) is committed on branch `ladder-caps/lane` at `702387c1b`;
landing to master is pending.

## Canonical homes (one clone each, outside this repo)

- `~/t27` -- the t27 family main clone (ladder and ECSM lanes live there as
  branches/worktrees)
- `~/t27os`, `~/trios`, `~/t27-mcp`, `~/trinity` -- fixed sibling homes
- `~/t27os-ladder` -- this repository
- `~/t27b-browser-agent`, `~/good-time-agency`, `~/999-multibots-telegraf`
  -- the remaining consolidated sources

Never litter: no clone or scratch tree in `~`, `~/t27-*`, `/tmp`.

## Quick checks

```sh
curl -s http://127.0.0.1:3131/health   # ladder: loopback only
```

## Archive Security Notice — RESOLVED 2026-12-14

The 4 plaintext archives containing Z.ai API keys were encrypted with **age (Argon2id, X25519 recipient key `age1jc7u0k5l9ppmvjgnt9z4aum6nvyhtmamyzyplcxfwswdhepkx5zq6ftnsu`)** and the plaintext copies deleted after SHA256 verification:

| Archive | SHA256 | Encrypted | Verified |
|---|---|---|---|
| `t27-vault-keys-2026-12-13-v3.tar.gz` | `e778f3eb3c9ab7e3037f72e0092ed2e7980d4a7e9a355215d755d948065fa5dc` | `.age` | ✅ |
| `t27-vault-keys-2026-12-13-complete.tar.gz` | `0aca9c99fa7e8d95305536bb701949dba1a8be436409b5bf19bd8c6f72d06bdb` | `.age` | ✅ |
| `t27-vault-keys-2026-12-13-vps-final.tar.gz` | `a72ffea254e9cb0ad4b09bbbd129745d5ae067fbd6342019f33562dc1fd4b4f9` | `.age` | ✅ |
| `t27-vault-keys-2026-12-13-complete-v2.tar.gz` | `c42aada32f24d33f8dbcf4a607594407a8bea77d883d65d4e7ea90f1ebb51fa5` | `.age` | ✅ |

Encrypted files: `/Users/playom/t27-vault-keys-2026-12-13-*.tar.gz.age`  
Private key: `/Users/playom/t27-vault-age.key` (store in password manager, not in repo).  
**Status: No plaintext archives remain on disk.**
