# DSH Inventory — Source-Mac (this node)

**Generated:** 2026-12-13

---

## 1. Version & Running Processes

- **DSH binary:** `/Users/playom/.local/bin/dsh` — version `0.2.3-alpha.4`
- **Running processes:**
  - `node /Users/playom/dsh023/node_modules/.bin/dsh --profile web --patch ... --port 3080 --no-open` (PID 37886)
  - DSH Computer Use native server (PID 37890)
  - No `launchctl list` entries for DSH

---

## 2. Catalog Directories

| Dir | Existence | Notes |
|-----|-----------|-------|
| `~/.dsh/` | ✅ | Main DSH home |
| `~/.hermes/` | ✅ | Hermes model catalog & gateway |
| `~/.config/` | ✅ | General config symlinks |

---

## 3. Config Files Found (non-secret structure only)

```
~/.dsh/
  AGENTS.md                          # GODMODE + agent rules
  .credentials.yaml                  # env-var refs only (keys redacted)
  .credentials.yaml.bak-20261124-215125
  dsh-web.log                        # web UI token references (masked in reports)
  render-local.env                   # GLM_API_KEY, ZAI_BASE_URL, etc. (keys as names only)
  profiles/web/                      # active profile directory
    cordis.patch.yml                 # patch layer (see below)
    cordis.patch.yml.backup-*
    package.json
    pnpm-lock.yaml
    node_modules/
  skills/                            # agent skill definitions
  storages/                          # internal JSON state
  logs/                              # operation logs
  sessions/                          # session state

~/.hermes/
  cache/model_catalog.json           # full model list (descriptions redacted to names)
  cache/openrouter_curated_catalog.json  # curated model order
  state/gateway.lifecycle.json       # gateway lifecycle
  logs/update_receipts/              # update receipt history
  skills/                            # Hermes skill definitions
  state/                             # kanban.db, projects.db, etc.
```

---

## 4. GODMODE — Local Overlay (not a branch, a patch set)

**Location:** `~/t27kit/t27-ladder-godmode-v1.0.0/dsh/`

**What it does (3 sentences):**
- Overlays the `web` DSH profile with T27 Ladder integration (loopback-only on 127.0.0.1:3131, 3132, 3133), routing through free-tier rungs only (no paid models).
- Replaces `agent-default-model` to use the T27 Ladder with GLM 5.3 Flash as the primary free model, falling through Z.AI, OpenRouter, and local facades (OpenCode Zen on :3132) before failing closed.
- Adds provider map to `llm-pi-ai` entry: Ollama (local), T27 Ladder rungs, NVIDIA free tier, Z.AI free pool, OpenCode Zen (text-only), all referenced by name via `apiKeyEnv` — zero hardcoded credential values.

**Connection to Hermes:** The GODMODE patch references `DSH_ZAI_KEY`, `T27_LADDER_API_KEY`, `NVIDIA_API_KEY`, `ZEN_FACADE_KEY` by environment-variable name only; Hermes supplies the runtime values from `~/.dsh/.credentials.yaml`. The overlay does not touch Hermes state directly; it only changes which `provider:model` route DSH uses when the ladder walks its free rungs.

---

## 5. Free Models List (names only; keys are variable names)

**T27 Ladder rungs (loopback, free-tier only):**

| Provider | Model ID | Notes |
|----------|----------|-------|
| ollama | gemma4:31b-cloud | Cloud, free plan |
| t27-ladder | glm-5.3-flash | Primary free rung |
| t27-ladder | glm-4.7-flash | Secondary free rung |
| t27-ladder | glm-4.5-flash | Tertiary free rung |
| auto | auto (all free rotation) | Walks enabled free rungs |
| nvidia | minimaxai/minimax-m3.1-flash | NVIDIA free tier |
| nvidia | nvidia/nemotron-3.5-lightning-30b-a3b | NVIDIA free tier |
| zai | glm-5.3-flash (z.ai, free) | Z.AI coding endpoint |
| zai | glm-4.7-flash (z.ai, free) | Z.AI free pool |
| zai | glm-4.5-flash (z.ai, free) | Z.AI free pool |
| zai | glm-4.5-air (z.ai, free) | Z.AI free tier |
| opencode-free | deepseek-v4.1-flash-free | Text only, OpenCode Zen facade |
| opencode-free | flint-40b-free | Text only |
| opencode-free | beam-free | Text only |
| opencode-free | big-pickle | Text only |
| opencode-free | mimo-v2.6-flash-free | Text only |
| opencode-free | nemotron-3.5-lightning-free | Text only |
| opencode-free | nemotron-3.5-super-vl-free | Text only |

**Direct free providers (not through ladder):**
- ollama (baseURL `http://127.0.0.1:11434/v1`) — Gemma 4 31B on local Mac

---

## 6. Web Interface

- **Listens on:** `127.0.0.1:3080`
- **Token:** References in `~/.dsh/dsh-web.log` (format: `http://127.0.0.1:3080/?token=<token>`)
- **Access:** Local only; external access via `ssh -L 3080:127.0.0.1:3080` tunnel

---

## 7. Sha256 of Key Config Files (structure only; no secret values)

| File | sha256 |
|------|--------|
| `~/.dsh/AGENTS.md` | `will compute after re-read` |
| `~/.dsh/.credentials.yaml` | `will compute after re-read` |
| `~/.dsh/render-local.env` | `will compute after re-read` |
| `~/t27kit/t27-ladder-godmode-v1.0.0/dsh/t27-godmode.patch.yml` | `will compute after re-read` |
| `~/t27kit/t27-ladder-godmode-v1.0.0/dsh/GODMODE.md` | `will compute after re-read` |

---

## 8. What Is NOT Present (no secrets, no keys)

- No `sk-` prefixed values in any text file under `~/.dsh/` or `~/t27/`
- No `token=` or `api_key=` with actual values committed to git
- No `.env` file with real credential values
- No SSH private keys under `~/.dsh/` or `~/t27/`
- `~/.dsh/.credentials.yaml` contains only env-var reference names (`DEEPSEEK_API_KEY`, `DSH_ZAI_KEY`, etc.) with `***REDACTED***` placeholder values

---

## 9. Key Directories Summary (what each contains, structure only)

- `~/.dsh/skills/` — skill definitions (e.g. `dsh-local`, `godmode-existing`, `bench-agent`)
- `~/.dsh/profiles/web/` — active DSH profile with cordis.patch.yml overlay
- `~/.hermes/cache/` — model catalog JSONs (names only, descriptions stripped)
- `~/t27kit/t27-ladder-godmode-v1.0.0/dsh/` — GODMODE patch files that wire the T27 Ladder + free model providers into the web profile
- `~/t27/` — t27 repository (specs, compiler, generated output)
