# t27os-ladder

One home for the T27 Ladder operations record and the consolidated T27-OS
agent work: ladder, ECSM lane, GPU-migrate lane, browser-agent,
good-time-agency, t27-mcp and the reels MCP server.

Canonical repository (GitHub: `gHashTag/t27os-ladder`). Pushing and merging
require owner GO per `AGENTS.md`. Created 2026-12-06. Operating law: AGENTS.md
(GODMODE ON, GO list included).

## Layout

| Path | What it is |
|---|---|
| `ledger/KNOWN_GOOD.md` | The ladder rollback-chain ledger, with the 2026-12-06 addendum (live-binary drift finding) |
| `ledger/t27os-ladder-512k-caps.md` | The canonical known-good release note (updated 2026-12-06) |
| `releases/t27os-ladder-512k-caps/ladder-native` | The pinned release binary, sha256 `905266dbb73bcd93...` |
| `releases/CHAIN_SHA256SUMS` | sha256 of every live and `prev-*` binary in `~/.t27os/bin` |
| `evidence/ladder-smoke-2026-11-22.txt` | The swap-by-swap smoke evidence behind the ledger |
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
