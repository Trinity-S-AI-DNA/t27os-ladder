# KNOWN GOOD -- T27 Ladder (host binary `~/.t27os/bin/ladder-native`)

Owner release record, 2026-11-22 / 2026-11-23. The ladder is the host binary
that `ai.t27.ladder` serves on 127.0.0.1:3131; the T27 OS app release
(`specs/t27os/release.t27`) is a different thing and does not cover it.

## Current known good (live on 3131)

| Field | Value |
|---|---|
| Release name | `t27os-ladder-8mib-timeouts` (swap 5) |
| Source commit | `01a2598cbf59` (PR #14232: idle 90 s + max-time 600 s) |
| Binary sha256 | `d6e90ddbe6e2b5ed11360c8c00e37696d5ebaa436c48c273660598b461f915f9` |
| Binary path | `~/.t27os/bin/ladder-native` |
| Link flags | `-stack_size 0x1000000` (16 MiB main stack, `otool` 16777216) |
| Caps | request 512 KiB / reply 8 MiB |
| Rollback (one step) | `~/.t27os/bin/ladder-native.prev-ccbde9e` |
| Measured | 3131 LISTEN; `/health` 200; live DSH call `rung=zai status=200` past the old 90 s cut |

## Named releases in the rollback chain

|| Release name | Commit | Binary sha256 (full) | Caps | Binary in the chain | Evidence |
|---|---|---|---|---|---|---|
| `t27os-ladder-512k-caps` | `1c44061f12` | `905266dbb73bcd930ff048fda7c30ec0758de05315c855745c08b64783bc67a5` | request 512 KiB / reply 512 KiB | `ladder-native.prev-1c44061` | `~/.t27os/ladder-smoke-2026-11-22.txt` (swap 3) |
| `t27os-ladder-0.3.0-build1430` | `98490d8` | `905266dbb73bcd930ff048fda7c30ec0758de05315c855745c08b64783bc67a5` | request 512 KiB / reply 512 KiB | `ladder-native.prev-98490d8` | evidence pending |
| `t27os-ladder-8mib-replies` | `ccbde9e630` | `9db33a7781c52bef143905e51cb640ebd9792d13dc8d0a3ccfb2b968b7be0d76` | request 512 KiB / reply 8 MiB | `ladder-native.prev-ccbde9e` | same file (swap 4) |
| `t27os-ladder-8mib-timeouts` | `01a2598cbf59` | `d6e90ddbe6e2b5ed11360c8c00e37696d5ebaa436c48c273660598b461f915f9` | request 512 KiB / reply 8 MiB, idle 90 s / max-time 600 s | `ladder-native` (LIVE) | same file (swap 5) |
| `t27os-ladder-512k-req` | `d1ab6a7844` | `a5b9bde3b32874c21c3c6737bb7b3fc8ed654139083aaffc297118832d60eccb` | request 512 KiB / reply 24 KiB | `ladder-native.prev-d1ab6a7` | same file (swap 2) |

`AUTO = VERIFIED` for `t27os-ladder-512k-caps` (owner retest in a new DSH chat,
2026-11-22) and for every later build in the chain.

## How to roll back

```text
launchctl bootout gui/$(id -u)/ai.t27.ladder
cp ~/.t27os/bin/ladder-native.prev-1c44061 ~/.t27os/bin/ladder-native
launchctl bootstrap gui/$(id -u) ~/Library/LaunchAgents/ai.t27.ladder.plist
curl -s http://127.0.0.1:3131/health
```

Never delete a `ladder-native.prev-*` file: the chain IS the rollback path.

## What this record does NOT do

- It does not remove the `dsh.json` plaintext-key risk (six keys still need
  delete/redact and rotation -- a separate owner gate).
- It does not stop a future merge from breaking the caps. That needs pinned
  regression tests in the repo and a check before the next swap (committed
  on branch `ladder-caps/lane` at `702387c1b`, landing pending; the spec
  home is `specs/t27os/`).
- It is not a monitor. After every swap: watch `/health`, 502/503, latency
  and upstream errors.

## Addendum 2026-12-06 -- consolidation and live-binary drift

- Consolidated 2026-12-06: the canonical copy of this ledger is now
  `~/t27os-ladder/ledger/KNOWN_GOOD.md` in the `t27os-ladder` repository;
  `~/.t27os/releases/KNOWN_GOOD.md` stays as a pointer for the rollback path.
- Drift finding (measured 2026-12-06, `shasum -a 256 ~/.t27os/bin/ladder-native`):
  the live binary hashes
  `9a82c47ac34434bdec9d65d2349f6a432ea56d8c7638379ff08d7cd03c54a1c3`
  (153,328 bytes, file dated 2026-12-04). The value matches no row above and
  is not the recorded swap-5 build (`d6e90ddb...`). Until that build is
  identified and re-recorded, treat `ladder-native` itself as unrecorded and
  use the chain binaries (`prev-ccbde9e`, `prev-1c44061`, ...) as the only
  known-good rollback targets.
- Re-check 2026-12-06: `/health` answered 200 (nvidia ok, zai ok, openrouter
  and ollama refused as expected, `last_good` nvidia); the pinned local
  checks passed 11/11 (untracked script, kept out of the repository per the
  only-t27 law).

## Addendum 2026-12-14 -- Z.ai key rotation and VPS integration

- **Z.ai keys rotated 2026-12-13/14**: Added 6 new Z.ai keys (ZAI_KEY_1..6) to local vault and VPS, bringing total to 7 keys
- **Key validation**: All 7 keys tested with `glm-4.5-flash` → HTTP 200, `glm-4.7-flash` working on keys 2 and 6
- **VPS sync 2026-12-13**: `/opt/good-root@130.17.9.230:.env` updated with 6 Z.ai keys (commented with emails), preserved NVIDIA key, service ready
- **SSH confirmed**: `root@130.17.9.230 port 22` working, exit status 0, services active
- **Ladder health**: `/health` now shows `zai: keys: 7, probe: ok, wired: true` (vs 1 before rotation)
- **Evidence**: `evidence/zai-keys-audit-2026-12-13.md` contains complete HTTP 200 audit
- **Archives**: 4 plaintext tar.gz files contain Z.ai keys and require owner GO for encryption/deletion

### Action items

1. Encrypt or delete these archives: `t27-vault-keys-2026-12-13-v3.tar.gz`, `t27-vault-keys-2026-12-13-complete.tar.gz`, `t27-vault-keys-2026-12-13-vps-final.tar.gz`, `t27-vault-keys-2026-12-13-complete-v2.tar.gz`
2. Consider rotating `TELEGRAM_BOT_TOKEN` and `BOT_TOKEN_12` (both expired as of 2026-12-14)
3. Consider reissuing NVIDIA API key from existing open archive 2026-12-12

## Addendum 2026-12-19 -- RealLM (swift15-xxs) live as head rung on playom

- Owner action executed on host `playom` (Gaia-MacBook-Air.local): the
  owner-provided RealLM access (`https://reallm.reactotron.ru/v1`, model
  `swift15-xxs`) is live in front of the ladder as a loopback head proxy on
  `127.0.0.1:3133` (`ai.t27.ladder-reallm`, `servers/ladder_reallm_head.py`).
  `ladder-buffer` moved to `127.0.0.1:3134` -> `ladder-native:3131`.
- `ladder-native` untouched: same PID 789, same SHA256
  `d6e90ddbe6e2b5ed11360c8c00e37696d5ebaa436c48c273660598b461f915f9`
  (`t27os-ladder-8mib-timeouts`). A new rung cannot be compiled into the
  binary without a t27 repo rebuild, hence the head proxy.
- Key stored in macOS Keychain `ai.t27.os/reallm` (value never written to a
  file or log); UI password not stored. Backups of the two plists and buffer
  script: `~/.t27os/backups/2026-12-19-reallm-head/`.
- Measured 2026-12-19 05:22–05:29 UTC: head `/health` 200 `keyPresent:true`;
  live DSH streams `head=reallm status=200` (e.g. 195,534 B body ttfb 35.76 s
  total 69.45 s; 193,236 B body ttfb 6.47 s total 11.18 s); forced-fallback
  test returned 200 from `glm-4.5-flash`; `ladder-buffer` queueDepth 0
  (`inFlight:false`) after the cutover (was 8–9 before).
- Deadline was raised after one 193 KiB request timed out at 49.8 s with the
  initial 15 s + 0.18 s/KiB rule; now 15 s + 0.35 s/KiB (cap 240 s). This is a
  measurement-based estimate.
- Evidence and rollback steps: `evidence/ladder-reallm-head-2026-12-19.md`.

#### Chain update (same day): NVIDIA → OpenCode Zen → RealLM

The head proxy `servers/ladder_reallm_head.py` now walks three
providers in order:

1. **NVIDIA** `https://integrate.api.nvidia.com/v1/chat/completions` — called
   directly (Keychain `ai.t27.os/nvidia`). Model substituted to
   `nvidia/nemotron-3.5-super-vl-120b-a12b` on first attempt. Verified: 200.
2. **OpenCode Zen** `https://opencode.ai/zen/v1/chat/completions` — called
   directly (not local Ollama). All free models tried in order:
   `deepseek-v4.1-flash-free`, `flint-v1.1-free`, `mimo-v2.6-flash-free`,
   `nemotron-3.5-super-vl-free`, `nemotron-3.5-lightning-free`,
   `muse-ember-1.1-free`, `big-pickle`, `hy4-flash-free`,
   `subq-savant-1.4-free`, `jev-1.13-free`. Returns 429 (free tier rate limit);
   circuit breaker disables provider for 60 s after 2 consecutive refusals.
   Retry-After header honored when present.
3. **RealLM** `https://reallm.reactotron.ru/v1/chat/completions` — called through
   OpenTrace `http://127.0.0.1:4000/v1` for tracing (Keychain `ai.t27.os/reallm`).
   Model substituted to `swift15-xxs`. Verified: 200, but slow (ttfb 4–70 s).

**Important:** OpenTrace npm binary cannot strip route prefixes, so NVIDIA and Zen
are called directly, not through OpenTrace. Only RealLM calls appear in OpenTrace
UI (`http://localhost:8080`) with `provider=reallm`. To see NVIDIA/Zen in OpenTrace,
route stripping must be added to OpenTrace or calls must be reported via its API.

**DSH Response Cache (before RealLM):**
- Key = SHA256(model + JSON(messages) + temperature + max_tokens)
- Bypass when temperature > 0 (non-deterministic) or stream=true
- TTL = CACHE_TTL_MS (default 1 hour = 3600000 ms)
- Max size = CACHE_MAX_SIZE (default 10000), LRU eviction on overflow
- Cache hit returns immediately without calling any provider

**Model substitution:** the client's model (`auto`, `swift15-xxs`, or any) is
replaced with the provider's correct model before the first attempt — no step
receives `auto` or `swift15-xxs`.

**Circuit breaker:** per-provider, 2 consecutive 404s disable the provider for
60 s. Breaker state is visible in `/health`. 429 responses are skipped immediately
without waiting for Retry-After (too long), but Retry-After header is logged.

Fallback on total refusal: `ladder-buffer:3134 -> ladder-native:3131`,
concurrency cap 4 in-flight calls. `ladder-native` binary untouched.

## Addendum 2026-12-20 — DSH Response Cache + OpenTrace API tracing

- **Response cache added** (`ladder_cache.t27` spec + Python implementation):
  key = SHA256(model + messages + temperature + max_tokens), TTL = 1 hour,
  max size = 10000 entries with LRU eviction. Cache bypassed for
  temperature > 0 or stream=true. Cache hits skip all provider calls and
  return immediately — eliminates repeated RealLM calls for identical prompts.
- **OpenTrace API tracing** (`specs/ladder/ladder_chain.t27` spec +
  Python implementation): every provider call (NVIDIA, Zen, RealLM) is
  recorded as an event in OpenTrace SQLite database via direct SQLite write
  to `~/.trace/trace.db`. Fields recorded: provider, model, status,
  latency_ms, agent_name (from X-Trace-Agent header). Request/response bodies
  are NOT stored — redact_fields=["messages"] in OpenTrace config prevents
  body storage.
- **OpenTrace HTTP API:** `POST http://127.0.0.1:4000/v1/chat/completions`
  used for tracing events. Direct SQLite write to trace.db used as fallback
  when OpenTrace HTTP API is unavailable.
- **NVIDIA_API_KEY in plist:** `ai.t27.ladder-reallm.plist` now includes
  `NVIDIA_API_KEY` environment variable read from Keychain
  `ai.t27.os/nvidia` at service start.
- **Cache eviction test:** verified with Python unit tests — cache hit returns
  cached response without provider call; cache miss proceeds through chain;
  expired entries (TTL exceeded) are evicted; cache size capped at
  MAX_CACHE_SIZE with LRU eviction.
