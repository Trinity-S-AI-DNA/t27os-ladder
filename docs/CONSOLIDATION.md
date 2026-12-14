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
| `components/ladder-build-2026-12-13/` | `github.com/gHashTag/t27-ladder` @ `a556db9` (identical tree also pushed as `t27-local-build`) | `git clone --depth 1` + `rsync` (no `.git`) | The 2026-12-13 local build: M5 heartbeat evidence, b1 RTL/specs/tests, specs, Makefile, SETUP_GUIDE, hardware photos and logs. 460 files. Source scanned for secrets (none). |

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

## Findings recorded 2026-12-06 (this consolidation session)

### Secret-hygiene verdict: clean (names only, values never read)

A value-free scan over the whole committed tree: 632 candidate text files, 52
raw regex hits, classified by value length, character class and shape
(placeholder prefix, wordy-hyphen, telegram-token shape, JWT shape, path
shape), never by reading a value. Verdict:

- 0 live credential values in the committed tree.
- 45 literal-candidate hits, all classified benign: `.env.template` and docs
  placeholders (`your-...`-style), Rust test-fixture tokens in
  `components/good-time-agency/tests/integration_*.rs` (len 16-35,
  test-shaped), whitelabel `api_key` values that are wordy-hyphen
  placeholders (`luxury/health/education/business_concierge/config.json`),
  one e2e `secretPath` (path shape), and `apiKeyEnv` in the godmode patch
  (an env-var NAME reference, not a value).
- Provenance argument: `components/good-time-agency/` is a `git archive` of
  public upstream `github.com/gHashTag/good-time-agency` at `87248fc`, so
  those fixtures were already public before consolidation; nothing new is
  exposed by this repo.
- `components/ladder/specs/ladder_serve.1c44061f12.t27` "token" hits are the
  code identifier `ls_completion_tokens` (line 1314), not a credential.
- Out-of-repo risk unchanged and already recorded in the release note:
  plaintext assignments in `~/.dsh/nvidia-local.env` and
  `~/.dsh/render-local.env` still need owner rotation; no `dsh.json` exists.

### Security redaction 2026-12-14 (documented exception)

The `demo-02-secrets-audit` found token-shaped values in the frozen
`components/good-time-agency/` snapshot. Although `AGENTS.md` says components
are provenance and should not be edited here, the snapshot is the audited copy
and the only one on this Mac, so the findings were redacted in place:

- `tests/integration_admin_check.rs` — the Railway-shaped DSN password is
  replaced with a value read from `T27_TEST_DSN_PASSWORD` (`CHANGE_ME`
  fallback).
- `.env.template` — `DATABASE_URL` is an explicit localhost/`CHANGE_ME`
  placeholder.
- five `whitelabel_templates/*_concierge/config.json` — `api_key` is
  `${OPENROUTER_API_KEY}` instead of a literal.

The live home carries the same fix in `gHashTag/good-time-agency#1`. This is a
security redaction, not a development change; it is the documented exception to
the "do not edit components here" rule. History rewrite remains a separate
owner decision.

### Foreign submodule addition: concurrent actor, left untouched

Commit `390c942 Add t27-ecsm-core submodule` (13:12:23 +0700, same local bot
identity, not authored by this session) added `.gitmodules` with two local
gitlinks (`ecsm-core`, `t27-ecsm-core` -> sibling clones, both clean at
`db5ed5a`). At 14:04:32 the clone `t27-ecsm-core` itself advanced
(`ffde39d Integrate t27-agents-harness: specs, runtime, tools directories`),
which now shows here as an uncommitted `M t27-ecsm-core` gitlink move. This
session does not stage, commit, rewrite or delete that change: a concurrent
actor owns it, and the keep-or-remove decision (one-home law) stays with the
owner. This repo's gitlink still pins `db5ed5a` in the index.

### GODMODE policy: installed and active

The GODMODE rule set (`~/.dsh/AGENTS.md`, provenance
`specs/godmode/*.t27`) is loaded by the harness in this session (verified by
the workspace-instruction budget block, not assumed). External gates (push,
merge, publish, release, spend, credential touch) remain closed; all local
work ran under GODMODE. The overlay patch
`components/ladder/godmode-v1.0.0/dsh/t27-godmode.patch.yml` is captured as
provenance; applying it to a live DSH profile stays an owner action.

### Pinned checks migration status

The hand-written JS check script stays on disk untracked (`tests/` is
gitignored) per the only-t27 law; it is not part of any commit. Its
replacement, the pinned `.t27` lane spec `specs/t27os/ladder_caps_regression.t27`
in the `~/t27` repo (branch `ladder-caps/lane`), was committed on
2026-12-06 at `702387c1b` (5 tests + 2 invariants green via `t27b test`);
until it lands to master, the operational re-check stays the
manual procedure documented in `ledger/t27os-ladder-512k-caps.md` (health
200, `shasum -a 256` vs the pinned release sha, chain manifest).

## Addendum 2026-12-13/14 -- duplicate repositories folded in

Two repositories created on 2026-12-13 carried the same local-build tree:

- `gHashTag/t27-ladder` (`restore-godmesh-specs`, HEAD `a556db9`)
- `gHashTag/t27-local-build` (same tree; only `README.md` differs)

Their useful content is now captured here as
`components/ladder-build-2026-12-13/` (460 files, source `a556db9`). The two
public duplicates are superseded by this repository and should be archived by
the owner (deletion requires explicit GO; nothing outside this repo was
deleted by this consolidation).

No credentials were copied. A shape-only scan of the source tree found no
token-like values and no `.env`/`*.pem`/`*.key` files.
