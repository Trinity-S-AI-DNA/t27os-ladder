# AGENTS.md -- t27os-ladder

## Critical operating rules (first lines)

- **Railway removed.** Production runs on VPS (`ssh symbiotic-team2`). Do not run `railway CLI`, do not execute `railway login`. `railway` is deleted from this project.
- **Supabase not used.** We have our own database. Do not request `SUPABASE_URL` or `SUPABASE_SERVICE_KEY`.
- **Public mini-app address:** `https://app.t27.ai` (render behind Caddy on `127.0.0.1:8090`, editor on `:8099`).
- **Secrets to VPS only encrypted.** Move secrets to the server only via `age`/`sops`, permissions `chmod 600`, outside repositories. Do not print or log secret values. Source of truth — Keychain or password manager.
- **Disk hygiene.** Do not start builds with less than 10 GiB free. Heavy builds and panels go to VPS. Before deleting anything ≥ 1 GiB, ask the owner and verify SHA-256 of local and remote copies match.
- **Model order:** NVIDIA → OpenCode Zen (free) → RealLM. RealLM calls go through OpenTrace `http://localhost:4000/v1` with header `X-Trace-Agent: <agent name>`; NVIDIA and Zen are called directly, but their events are written to the OpenTrace trace DB with `provider`, `model`, `status`, `latency_ms` and `agent_name`.
- **Watchdog:** `specs/ladder/ladder_watchdog.t27` defines watchdog state machine (IDLE → RUNNING → STALLED → RECOVERING → FAILED) with 20 tests. Monitors agent heartbeats, disk space (10 GiB threshold), circuit breakers per provider, and escalates to Telegram on failed recovery. Specs in `specs/ladder/*.t27` with 60 tests.
- **Response cache:** SHA256(model + messages + temperature + max_tokens), TTL 1 hour, max 10000 entries LRU. Bypassed when temperature > 0 or stream=true.
- **Before deleting a checkout:** `git status` must be clean and `git log origin/HEAD..HEAD` must be empty (everything pushed).
- **w3070 under repair and excluded.** No work on w3070 without explicit owner confirmation.
- **VPS quota:** `~/agent-files/` capped at 100 GiB; archives older than 30 days are subject to cleanup.
- **Git hygiene — commit and push your work.** Before every stop and after each completed step: `git status`; commit only your own files by name (never `git add -A`); commit-message style `type(area): what was done`; `git push` the branch, no `--force`. The working copy must be clean when you stop. Do not commit or delete other agents' / pre-existing changes — list them separately instead. Put failed experiments in a separate commit or a `wip/…` branch; never leave them as untracked files.

Operating law for this repository. GODMODE is ON for this installation
(`~/.dsh/AGENTS.md` is the installation-wide policy set); this file carries
the repo-specific additions. Nothing here re-grants an external action.

## What this repo is

The one home for the T27 Ladder operations record (ledger, pinned release
binaries, evidence, rollback chain manifest) and the consolidation point for
seven work streams: ladder, ECSM lane, GPU-migrate lane, browser-agent,
good-time-agency, t27-mcp and the reels MCP server. Provenance for every
component: `docs/CONSOLIDATION.md`.

This repo is local-only. No remote is configured. The first push to any
remote requires owner GO.

## GODMODE

- Routine work proceeds without waiting for GO: reading, writing, local
  commits, tests, snapshots, evidence collection.
- GO is still mandatory for: merging to a shared branch, production deploy,
  pushing this repo anywhere, publishing a release or package, posting to any
  account, spending, touching a credential, and deleting anything outside
  this repo (including any `ladder-native.prev-*` binary).
- A handoff without evidence is not a handoff: name the file, the command,
  the SHA, or the path.

## Ladder law (inherited from the ledger)

- The ladder is loopback only (127.0.0.1:3131). Never expose it publicly.
- It walks free rungs only. A paid rung is never selected by the rotation.
- When every rung fails it answers the honest fail-closed body; never paper
  over a failure with retries that hide it.
- The chain is DSH -> 3133 (head: NVIDIA -> Zen -> RealLM) -> 3134 (buffer) ->
  3131 (ladder-native), OpenTrace on 4000, dashboard on 8080. A service is
  "working" only when every rung it needs answers `/health` — one port is not
  a check.
- Never write a check mark without the command output that proves it.
- Never write to `main` without an explicit owner command; with one, no force
  and no history rewrite (owner command 2026-12-20).
- Never delete a `ladder-native.prev-*` file: the chain IS the rollback path.
- Before any binary swap run the pinned checks (currently a local untracked
  script; the `.t27` lane spec is committed on `ladder-caps/lane` at
  `702387c1b`, landing pending); after any swap watch
  `/health`, 502/503, latency and upstream errors.

## Language law

- Authored code in the t27 family is `.t27` only (owner rule, restated
  2026-12-06). Hand-written JS/TS/Rust/Python/shell does not enter this
  repository or the lanes in `~/t27`; the `tests/` folder is a local-only,
  gitignored convenience. Components under `components/` are provenance
  snapshots of past work and are not authored code.

## Working rules

- Prose in this repository is English.
- No key, token, password or credential value in any file, commit, log or
  report; reference secrets by environment-variable or keychain name only.
- A number is a measurement only with its command, its file or its source.
  An estimate is labelled an estimate; a dry run never changes a claim.
- Components under `components/` are provenance snapshots. Do not edit them
  here; the fixed homes keep the live work (see docs/CONSOLIDATION.md).
- Every report ends with the canonical `STATUS` block from
  `docs/UNIVERSAL_AGENT_PROMPT_V3.md` §12 (`STATUS` / `ISSUE` / `TESTS` /
  `BLOCKERS` / `NEXT_STEP`). `RETRO` and `MEMORY` follow it.

## Agent operating prompt (V3)

All T27OS agents, lanes and subagents run under
`docs/UNIVERSAL_AGENT_PROMPT_V3.md` (economy-first, evidence-first,
UI Kit-first, self-improvement loop: task -> evidence -> retro -> rule ->
memory -> next task). It does not re-grant any external action; the GO list
above still applies.

## Disk hygiene: move to fornex (symbiotic-team2) before deleting anything

Never delete a file or directory that cannot be restored without first moving it to fornex (`ssh symbiotic-team2`), folder `~/agent-files/<agent or repo name>/`. `w3070` is not accepting — its filesystem is read-only (under repair).

- Archive with `tar -czf` (or rsync). Secrets moved to the server only encrypted via `age`/`sops`, permissions `chmod 600`, not committed to Git in plaintext. Source of truth — Keychain / password manager. Own keys for each agent where possible, not one shared key for everyone.
- On the server run `df -h` first; upload only if at least 10 GiB remains free after the copy. Total `~/agent-files/` on the server is capped at 100 GiB; archives older than 30 days are subject to cleanup.
- Compute `shasum -a 256` (macOS) / `sha256sum` (Linux) locally and on the server after upload; delete the local copy only when the hashes match.
- Do not archive rebuildable caches and builds (DerivedData, npm/pnpm/cargo caches). `node_modules` — do not move, delete from inactive checkouts in place only after verifying `git status` is clean and `git log origin/HEAD..HEAD` is empty (everything pushed).
- Final `.bit` FPGA bitstreams are not cache — keep the hash and a copy on the server, delete locally only after verification.
- For large irreversible deletions (≥ 1 GiB, e.g. Claude session history) ask the owner for explicit confirmation before deleting. While waiting for an answer, the agent continues other tasks instead of idling.

## 10. Agent isolation and permissions (all repos)

Standing permissions (no approval needed):
- Read-only inspection; install into user dirs (no sudo); run/restart own `systemd --user` units;
  delete regenerable caches; commit to a working branch and open a PR.
Ask the owner once (never silently):
- sudo; front proxy (80/443) or DNS; main merge, force-push, release/tag;
  keys, tokens, age.key; exposing any interface publicly; deleting repos or app data;
  w3070 and Hermes.

Isolation (fornex, no root):
- Run untrusted agent code with `systemd-run --user`: InaccessiblePaths for
  ~/.t27-vault, ~/age-keys, ~/.ssh and CLI token dirs; ReadWritePaths only for the
  task workdir; PrivateTmp=yes; NoNewPrivileges=yes; MemoryMax and TasksMax set.
- Prefer a TemporaryFileSystem on $HOME with explicit read-only binds (allowlist).
- `unshare -U` alone is NOT a sandbox (does not hide files). `ProtectHome=yes` did
  not block vault reads. bubblewrap needs subuid/subgid (root).
- Secrets: never inside the sandbox; use a credential proxy. Network: allowlist at
  firewall level until PrivateNetwork is verified.
- Every sandbox run writes a log entry under agent-files/state/.

Reporting:
- No "done" without command output. Unverified = UNKNOWN.
