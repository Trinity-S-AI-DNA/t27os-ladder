# RealLM (swift15-xxs) access verification — additional free rung

**Date:** 2026-12-18
**Source:** owner-provided endpoint (Telegram, 2026-11-17, Андрей Озерков)
**Status:** ✅ verified operational

## Endpoint

| Field | Value |
|---|---|
| UI | `https://reallm.reactotron.ru` (redirects to `/ui/`, HTTP 200) |
| API base | `https://reallm.reactotron.ru/v1` (OpenAI-compatible) |
| Model | `swift15-xxs` |
| Max input | 204,800 tokens (from `/v1/models`) |
| Max output | 8,192 tokens (from `/v1/models`) |
| Tool calls | yes (probe: `finish_reason: tool_calls`) |
| Reasoning | yes (`reasoning_content` in responses) |
| Auth | Bearer key, referenced as env var `REAL_LM_API_KEY` (value never committed) |
| Rung class | free (owner-hosted reactotron deployment, provided by the owner) |

## Verification commands and results (2026-12-18)

```sh
# UI reachable (307 -> /ui/ -> 200)
curl -s -o /dev/null -w "%{http_code} %{redirect_url}" https://reallm.reactotron.ru
# -> 307

curl -s -o /dev/null -w "%{http_code}" -L https://reallm.reactotron.ru
# -> 200 (final URL https://reallm.reactotron.ru/ui/)

# Model list with the owner key (value not shown; held as REAL_LM_API_KEY)
curl -s -H "Authorization: Bearer $REAL_LM_API_KEY" \
  https://reallm.reactotron.ru/v1/models
# -> HTTP 200
# {"data":[{"id":"swift15-xxs","object":"model","max_input_tokens":204800,
#  "max_output_tokens":8192}]}

# Chat completion smoke (prompt "ping", max_tokens 5)
curl -s -H "Authorization: Bearer $REAL_LM_API_KEY" -H "Content-Type: application/json" \
  https://reallm.reactotron.ru/v1/chat/completions \
  -d '{"model":"swift15-xxs","messages":[{"role":"user","content":"ping"}],"max_tokens":5}'
# -> HTTP 200, chat.completion returned
# timings: prompt 46.6 tok/s, generation 52.2 tok/s (single small sample)

# Tool-call support probe (calculator function declared)
curl -s -H "Authorization: Bearer $REAL_LM_API_KEY" -H "Content-Type: application/json" \
  https://reallm.reactotron.ru/v1/chat/completions \
  -d '{"model":"swift15-xxs","messages":[...],"tools":[{"type":"function",...}],"max_tokens":100}'
# -> HTTP 200, finish_reason "tool_calls", valid tool_call object returned
# -> reasoning_content also present (reasoning model)
```

## Where it is wired (2026-12-18)

- **OpenCode (this host, `playra`):** global
  `~/.config/opencode/opencode.json` — provider `reallm`, model
  `reallm/swift15-xxs`; key read from
  `~/.config/opencode/secrets/reallm-api-key` (0600) via `{file:…}`.
- **Hermes (this host):** `~/.hermes/config.yaml` `providers.reallm`
  (`base_url` + `key_env: REAL_LM_API_KEY`); key appended to
  `~/.hermes/.env` (0600). Not set as default or fallback — available via
  the model picker / `--provider reallm`.
- **Ladder (host `playom`):** NOT changed from this host. The live ladder
  config lives on `playom` (`~/.t27os`); adding the rung there is a separate
  owner action on that machine.

## Security notes

- No key or password value in this report (repo law: names only).
- The UI login password was provided by the owner for the web UI only; it is
  not stored anywhere by this change.
- Key storage: `~/.config/opencode/secrets/reallm-api-key` and
  `~/.hermes/.env`, both mode 0600, outside any git tree.
