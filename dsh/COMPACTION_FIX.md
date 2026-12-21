# DSH compaction fix - 2026-11-27

## Symptom

`Cannot switch to auto/auto: context compaction failed: Request timed out ... UND_ERR_HEADERS_TIMEOUT`.
Agents had not failed before this session.

## Root cause (three findings, 2026-11-27)

1. SDK timeouts were raised to `timeoutMs: 3600000` / `streamIdleTimeoutMs: 3600000`
   but Node's undici `headersTimeout` stayed at its 300000 ms default. A request
   that waits in the ladder queue emits no response headers for more than 5 min,
   so the OpenAI SDK raises `UND_ERR_HEADERS_TIMEOUT` exactly as its message says.
   Context compaction is the longest request, so it fails first.
2. A merged provider map declared `apiKeyEnv: NVIDIA_API_KEY_1`. That name does
   not exist in `~/.dsh/.credentials.yaml` (the real name is `NVIDIA_API_KEY`).
   An unresolvable `apiKeyEnv` kills the whole `llm-pi-ai` row: the effective
   provider has an empty base URL, and every new turn then fails with
   `Connection error.: Invalid URL (ERR_INVALID_URL)`. This was confirmed by
   reverting the merge (a short turn succeeded), then by reintroducing only
   `auto` with a real key (model switch and turn succeeded).
3. The effective profile patch `~/.dsh/profiles/web/cordis.patch.yml` and the
   command-line `--patch` files each replace the whole `llm-pi-ai` row; one
   shadows the other. Which map wins depends on patch order, so the six-provider
   map must live in exactly one place.

The 1-hour values themselves are not new: `cordis.patch.yml` already used them
on direct `:3131` (headers arrive immediately there). The regression was the
missing undici dispatcher plus a provider map with one bad credential name.

## Fix applied

- `~/.t27os/lib/dsh-fetch-timeout.cjs`: preload that installs one process-wide
  undici dispatcher with `headersTimeout = bodyTimeout = 3600000` ms and
  `connectTimeout = 30000` ms. It does **not** replace `globalThis.fetch`: Node's
  built-in fetch resolves the global dispatcher, and an explicit per-request
  dispatcher still wins. A fetch replacement was tried first and reverted; it
  created the `ERR_INVALID_URL` path below and debug instrumentation showed the
  failure never came from the preloaded fetch.
- `~/.local/bin/dsh`: main process starts with
  `node --require ~/.t27os/lib/dsh-fetch-timeout.cjs ...`. Children are
  unaffected. Backup: `~/.local/bin/dsh.before-undici-*` and
  `~/.local/bin/dsh.before-setglobal-*`.
- The six-provider map lives only in `t27-godmode.patch.yml`, which launchd
  applies with `--patch`. Fixed `NVIDIA_API_KEY_1` -> `NVIDIA_API_KEY` and
  restored `ollama`. Effective providers: `ollama`, `t27-ladder`, `auto`,
  `nvidia`, `zai`, `opencode-free`.
- `~/.dsh/profiles/web/cordis.patch.yml` was reverted to its known-good base
  (`ollama`, `t27-ladder`, plus a safe `auto` that reuses
  `T27_LADDER_API_KEY`). Backup: `cordis.patch.yml.after-merge-*`.
- `t27-ladder` and `auto` baseURL stay at `http://127.0.0.1:3131/v1` (loopback).
  ORCA/OpenCode keep using the buffer on `:3133`.
- Default model: `t27-ladder / glm-5.3-flash` (from the kit overlay).

Backups: `cordis.patch.yml.before-merge-*`, `t27-godmode.patch.yml.before-merge-*`,
`~/Library/LaunchAgents/ai.t27.dsh.plist.before-patch-drop-*`.

## Verification

- Preload check: global dispatcher options are
  `headersTimeout=3600000, bodyTimeout=3600000, connectTimeout=30000`.
  A separate 2 s dispatcher made native `fetch` fail with
  `UND_ERR_HEADERS_TIMEOUT`, proving native fetch resolves the userland global
  dispatcher (no fetch replacement needed).
- `dsh --profile web --patch <kit> --patch <zen> --dump-config` -> six providers
  (`ollama`, `t27-ladder`, `auto`, `nvidia`, `zai`, `opencode-free`), default
  `t27-ladder / glm-5.3-flash`.
- DSH relaunched by launchd with the `--require` flag and both patch args;
  `:3080` answers 401 without a browser token (expected). The fresh token URL
  is in `~/.dsh/dsh-web.log`; its value is never printed.

UI check in the dedicated BrowserOS tab (2026-11-27): `/model` picker shows all
six groups plus DeepSeek. Switch `t27-ladder/glm-5.3-flash -> auto/auto`
compacted and returned `OK-AUTO` (1 m 58 s); switch back compacted and returned
`OK-BACK` (9 s). A final turn on `auto` returned `OK-FINAL` (5 s). No new
compaction error, `ERR_INVALID_URL` or `UND_ERR_HEADERS_TIMEOUT` after the fix.

## Alignment with the other repositories

`~/deepseek-harness/.agents/notes/implemented/architecture/2026-08-27-outbound-proxy-policy.md`
records the house pattern: one policy resolved once from the launch environment
and installed as the process-wide dispatcher before any entry mounts, so every
plain `fetch()` and every SDK that reaches `globalThis.fetch` is covered; an
explicit per-request dispatcher still overrides the global one. The preload here
is the equivalent single site for DSH. The same note rejects `NO_USE_ENV_PROXY`
and records that Pi uses `undici.install()`; that alternative was not taken
because it also replaces `Headers`, `Request`, `WebSocket`, `FormData` and event
globals, which is broader than this fix. Replacing `globalThis.fetch` was also
tried and reverted: Node's native fetch resolves the global dispatcher, so
`setGlobalDispatcher` is sufficient and changes fewer globals.

The five-minute `streamIdleTimeoutMs` precedent is documented in
`2026-06-21-bounded-llm-request-recovery.md`; the hour-long value is the local
ladder overlay, not an upstream default.

## Additional verification (2026-11-27)

- Direct SDK requests inherit the process-wide dispatcher; no SDK patch is
  needed once the preload has installed it.
- Direct SDK chat through `http://127.0.0.1:3131/v1` with model
  `glm-5.3-flash` returned OK; the ladder rewrote the rung to
  `minimaxai/minimax-m3.1-flash`, proving the transport and provider route work.
- DSH web auth still mints a cookie from the fresh launch URL: `index=200`,
  cookie jar populated. No token value was printed.
- Effective dump: six providers (`ollama`, `t27-ladder`, `auto`, `nvidia`,
  `zai`, `opencode-free`), default `t27-ladder / glm-5.3-flash`.
- `dsh headless` with the same patches reports `MISSING_CREDENTIAL` for
  `T27_LADDER_API_KEY`; that profile does not resolve the credential that the
  web profile stores. This is a separate headless-profile gap, not the web
  regression, and was left unchanged.

Learning recorded in `~/t27/.trinity/experience.md`.
