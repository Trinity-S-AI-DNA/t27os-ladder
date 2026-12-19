# Ladder head rung — RealLM (swift15-xxs) live on host playom

**Date:** 2026-12-19
**Host:** `playom` (Gaia-MacBook-Air.local), macOS arm64
**Status:** live; ladder-native binary unchanged
**Source:** owner request in Telegram, 2026-12-19 ("ещё доступ есть, добавь в ладдер"), credentials from owner (2026-11-17, Андрей Озерков)

## What changed

| Piece | Before | After |
|---|---|---|
| `127.0.0.1:3133` (DSH `t27-ladder` / `auto` baseURL) | `ladder-buffer` → `ladder-native:3131` | new `ai.t27.ladder-reallm` head proxy → RealLM first; fallback to `ladder-buffer:3134` → `ladder-native:3131` |
| `127.0.0.1:3134` | unused | `ladder-buffer` (`BUFFER_PORT=3134`) → `ladder-native:3131` |
| `127.0.0.1:3131` | `ladder-native` (PID 789) | unchanged (same PID, same binary) |
| Key | — | macOS Keychain service `ai.t27.os`, account `reallm` (value never written to a file or log) |

- Head proxy: `~/.t27os/bin/ladder-reallm.mjs` (shebang Node, launchd `ai.t27.ladder-reallm`)
- Plist: `~/Library/LaunchAgents/ai.t27.ladder-reallm.plist`
- Plist edit: `~/Library/LaunchAgents/ai.t27.ladder-buffer.plist` got `EnvironmentVariables.BUFFER_PORT=3134`
- Backups (plist, buffer script, before-SHA256): `~/.t27os/backups/2026-12-19-reallm-head/`
- Logs: `~/.t27os/ladder-reallm.log`, `~/.t27os/ladder-buffer.log`, `~/.t27os/ladder.log`

Why a head proxy: `ladder-native` takes its rung table (`nvidia -> zai ->
openrouter -> ollama`) from the compiled spec; a new provider cannot be added
without a rebuild from the t27 repo. The proxy adds the owner's RealLM access
as the first rung without touching the binary or its rollback chain.

### Head proxy behaviour

- Loopback only (`127.0.0.1:3133`).
- `POST /v1/chat/completions`: rewrites `"model"` to `swift15-xxs`, sends to
  `https://reallm.reactotron.ru/v1/chat/completions` with the Keychain key,
  streams a 200 straight back (SSE or JSON).
- On non-200, network error, or a size-scaled header deadline it forwards the
  **untouched original body** to `127.0.0.1:3134` (`ladder-buffer`).
- Circuit breaker: 2 consecutive RealLM refusals open it for 60 s (skips
  RealLM, straight to the ladder buffer).
- Concurrency cap: 4 in-flight RealLM calls; extra requests fall back at once.
- Header deadline: `15 s + 0.35 s/KiB`, capped at 240 s for streams; 240 s for
  non-stream JSON. (A 193 KiB DSH body once needed >50 s; a 0.18 s/KiB
  deadline cut it at 49.8 s, then a later 193 KiB body had TTFB 6.5 s.)
- `GET /health` answers immediately; never touches the model.

## Verification (2026-12-19, UTC+7 ~12:22–12:28)

```text
# /health on the head
curl -s http://127.0.0.1:3133/health
-> {"ok":true,"service":"ladder-reallm-head","listening":"127.0.0.1:3133","head":"reallm",
    "model":"swift15-xxs","endpoint":"https://reallm.reactotron.ru/v1",
    "fallback":"127.0.0.1:3134","keyRef":"ai.t27.os/reallm","keyPresent":true,
    "concurrency":4,...}

# /health on the moved buffer
curl -s http://127.0.0.1:3134/health
-> {"ok":true,"service":"ladder-buffer","listening":"127.0.0.1:3134",
    "upstream":"127.0.0.1:3131", ...}

# chat through the head (stream, model asked glm-5.3-flash -> rewritten)
POST http://127.0.0.1:3133/v1/chat/completions
-> HTTP 200, SSE chunks with "model":"swift15-xxs", delta.reasoning_content + content

# RealLM direct probes (owner key from keychain, value not shown)
/v1/models -> 200 {"id":"swift15-xxs","max_input_tokens":204800,"max_output_tokens":8192}
/1.1k-token prompt -> TTFB 4.2 s; 32 KiB body -> 6.2 s; 120 KiB body -> 14.8 s
120 KiB response timings: prompt_n=24061, prompt_ms=11304.7, prompt_per_second=2128.4

# live DSH traffic after the cutover (ladder-reallm.log)
head=reallm status=200 stream=true bytes=193236 ttfb=6465ms total=11183ms
head=reallm status=200 stream=true ttfb=... (more entries; stats.reallm200 rising)

# fallback proof (throwaway instance on :3135, keychain account "missing-test")
POST :3135/v1/chat/completions
-> log: "no reallm key in keychain; fallback"
-> HTTP 200 from ladder-native via :3134: {"model":"glm-4.5-flash", ... "content":"7"}

# queue state after cutover
curl -s http://127.0.0.1:3134/health
-> queueDepth 0, inFlight false (was 8–9 before the change)
```

- `ladder-native` SHA256 before and after:
  `d6e90ddbe6e2b5ed11360c8c00e37696d5ebaa436c48c273660598b461f915f9`
  (`t27os-ladder-8mib-timeouts`, PID 789 untouched).
- `ladder-reallm.mjs` SHA256 after tuning:
  `dcbb60cf197d33dbad5ba9db097968629e3ca82aa0f6c5cf101a3cda90ee8def`.
- No DSH errors in `~/.dsh/dsh-web.log` after the cutover (only the
  pre-existing DeepSeek model-listing timeouts remain).
- Post-tune spot check (2026-12-19 05:32 UTC): head stats `accepted 11,
  reallm200 6, reallmRefused 0, fallbacks 0, breakerSkips 0, busySkips 0`;
  `ladder-buffer` on :3134 `queueDepth 0, inFlight false`.
- Secret handling: API key only in Keychain `ai.t27.os/reallm`; UI password
  was not stored (same policy as `reallm-swift15-access-2026-12-18.md`).

## Rollback

```text
launchctl bootout gui/$(id -u)/ai.t27.ladder-reallm
cp ~/.t27os/backups/2026-12-19-reallm-head/ai.t27.ladder-buffer.plist ~/Library/LaunchAgents/ai.t27.ladder-buffer.plist
launchctl bootout gui/$(id -u)/ai.t27.ladder-buffer
launchctl bootstrap gui/$(id -u) ~/Library/LaunchAgents/ai.t27.ladder-buffer.plist
curl -s http://127.0.0.1:3133/health   # back to the old ladder-buffer on 3133
```

Optional key removal: `security delete-generic-password -s ai.t27.os -a reallm`.
`ladder-native` is not touched by rollback; its chain is unchanged.

## Open points

- RealLM is a reasoning model (`reasoning_content` deltas). DSH accepted the
  first live streams without errors; check a full long tool-using turn in the
  web UI before calling it verified for tool loops.
- One 193 KiB request hit the old 49.8 s deadline; the raised deadline
  (15 s + 0.35 s/KiB) is a measurement-based estimate, not a guarantee.
- This is a loopback proxy in front of the ladder, not a rung compiled into
  `ladder-native`; a proper in-binary rung needs a t27 repo build.

```text
STATUS: LIVE — RealLM (swift15-xxs) head rung on 127.0.0.1:3133, fallback ladder-buffer on :3134 -> ladder-native :3131
ISSUE: compiled ladder-native cannot take a new rung; added as a loopback head proxy instead
TESTS: head /health 200 keyPresent=true; chat stream 200 model=swift15-xxs; live DSH request 193236 B ttfb=6465 ms total=11183 ms; forced fallback -> 200 glm-4.5-flash; ladder-native sha unchanged d6e90ddb...
BLOCKERS: none for the head rung; long tool-loop turn in the web UI not yet observed end to end
NEXT_STEP: watch ladder-reallm.log + 3134 queue for 24 h; if RealLM proves stable, fold the rung into specs/t27os/ladder.t27 on a rebuild
```
