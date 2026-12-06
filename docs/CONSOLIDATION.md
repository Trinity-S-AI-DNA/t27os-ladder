# CONSOLIDATION -- what came from where

Consolidated 2026-12-06. Every component below is a provenance snapshot:
its live work stays in the fixed home named in the last column; this repo
holds the captured state so the operations record is self-contained.

| Component | Source home | Method | Captured state |
|---|---|---|---|
| `ledger/`, `releases/`, `evidence/` | `~/.t27os/releases/`, `~/.t27os/bin/`, `~/.t27os/ladder-smoke-2026-11-22.txt` | `cp` + `shasum -a 256` over the whole chain | Ledger as of 2026-11-22/23 plus the 2026-12-06 addendum (drift finding: live binary `9a82c47a...` unrecorded) |
| `components/ladder/godmode-v1.0.0/` | `~/Downloads/t27-ladder-godmode-v1.0.0/` | `cp -R` | The v1.0.0 kit: GODMODE policy, DSH patch overlay, plist template, 8mib-timeouts binary, SHA256SUMS. Scanned before copy: no credential values, keys by env/Keychain name only |
| `components/ladder/config/` | `~/.config/t27-ladder/`, `~/Library/LaunchAgents/ai.t27.ladder.plist`, `~/.t27os/nginx-ladder.conf`, `~/.t27os/t27-lagger.mk` | `cp` | Legacy Node ladder assets (2026-10-28) + the live launchd unit. `config.json` scanned: only `$ENV` references, zero literal secrets |
| `components/ladder/specs/` | `~/t27` commit `1c44061f12`, worktree `~/t27-wt-ladder8m` (branch `ladder-reqcap-8m`) | `git show` + `cp` | The release-commit spec (`REQ_CAP/REPLY_CAP = 524288` verified), the lane tip and the scratch spec |
| `components/ecsm/` | worktree `~/t27-ecsm-wt` (branch `ecsm-machine-m1`, base `c8602a93b` + untracked files) | `cp` of lane-owned files | 32 files: `specs/port/` conformance specs, `evidence/kv_control_ecsm/` (E1-E6 chain), `parser_evidence/`, machine sources. Shared t27-infra files (compiler, codegen) not duplicated |
| `components/gpu-migrate/` | `~/t27` branch `rescue/gpu-migrate-specs` + `~/t27os/evidence/model/GPU_RUN_PLAN.md` | `git show` + `cp` | `specs/gpu/{host_profile,migrate_plan,wrapper_contract}.t27` + the GPU run plan |
| `components/browser-agent/` | `~/t27b-browser-agent` | `git archive HEAD` | Full tracked tree at `029de9a` (M3+: chrome auto-discovery, run-shot CLI); 132 files |
| `components/good-time-agency/` | `~/good-time-agency` | `git archive HEAD` | Full tracked tree at `87248fc` (strict dark default); 560 files, 6.5 MiB -- no build artifacts, no `.git` |
| `components/mcp/` | `~/t27-mcp` | `git archive HEAD` | Full tracked tree at `436e36f` (feat/t27f-live-hud); 66 files |
| `components/reels/` | `~/999-multibots-telegraf` | `cp` of the reels-owned files | `src/reels-mcp/{main,server}.ts`, `scripts/reels-mcp-smoke.mjs`, `scripts/reel-check.py`; the 970 MiB repo stays home |

## What was deliberately NOT copied

- Whole `~/t27` worktrees (451M / 394M): only lane-owned files came over;
  shared t27-infra edits stay in the t27 repo and its branches.
- `~/t27os` runs/evidence beyond the GPU run plan: it is a fixed home of its
  own, not a consolidated stream.
- Any credential value: every source was scanned before copy (names only,
  never values). Findings recorded in the release note, not in code.

## GO list (unchanged by consolidation)

Merging to a shared branch, production deploy, pushing this repo anywhere,
publishing a release or package, posting, spending, touching a credential,
deleting a rollback binary. Everything else ran under GODMODE.
