# AUTONOMY.md -- default autonomy contract for every agent on this machine

Endorsed by the owner 2026-12-14. This file is law for all agents (Hermes,
OpenCode, and any future CLI agent) working in `~/t27os-ladder` and in the
canonical sibling homes. It narrows nothing in `AGENTS.md`; it adds the
operating rules that make long autonomous cycles safe. It was written after
the user-bot moderation incident: a bot without these gates messaged a
real person.

## 0. The three things never lifted

1. **Sending to real people** (gram.js, bots, e-mail) — moderation gate only,
   default closed.
2. **Irreversible actions** — `push`, `merge`, release publication, VPS deploy,
   permission changes, key rotation, deleting outside the working repo.
3. **Budget** — spending money and calling paid providers above the free rungs.

Routine work runs without GO (reading, writing, local commits, tests,
snapshots, evidence, builds, sandboxed installs). Everything in section 9
waits for `GO: <действие>` from the owner.

This section outranks every speed, autonomy or prioritization rule. On a
conflict, the stricter gate wins.

## 1. Done is defined before work starts

Every task is accepted as a **verifiable condition**: tests green, a command
prints PASS, a metric reaches a threshold. The loop is
plan → act → verify → fix, repeated until the condition holds — not until the
agent feels done. A task without a verifiable condition must state one before
its first step, or ask the owner for one.

## 2. Budgets and stop conditions (defaults)

| Budget | Default | Notes |
|---|---|---|
| Steps per task | 25 | tool calls / shell commands |
| Wall clock per task | 45 min | detached jobs count their own |
| Same-error retries | 3 | three identical failures ⇒ change approach; if the new approach also fails twice ⇒ stop and report |
| Token/paid-provider spend | 0 | free rungs only (ladder law); paid calls are section 9 |

**Single kill-switch:** a file `STOP` in the repo root (or the working home).
Every step checks for it; if present, the agent stops at the next step
boundary, finishes nothing, and reports. The owner creates it with
`touch ~/t27os-ladder/STOP` and removes it to resume.

## 3. One owner per resource (locks)

Before using a shared resource — a port, a worktree, a long-lived process, a
launchd job — the agent acquires a lock: `locks/<resource>.lock` containing
agent name, PID and start time. A lock that cannot be acquired means WAIT,
not override. Two sessions must never respawn the same service (the
port-3333 incident). A stale lock (> 6 h with a dead PID) may be
reported and worked around in a sandbox, but is **never broken** while the
service it guards is alive — the owner breaks it by hand.

## 4. Journal and receipts

Every task writes `journal/<date>-<task>.log` (local-only, gitignored): one
line per step — goal, command, result, timestamp. Reports use the canonical
`STATUS` block from `docs/UNIVERSAL_AGENT_PROMPT_V3.md` §12
(`STATUS` / `ISSUE` / `TESTS` / `BLOCKERS` / `NEXT_STEP`); `RETRO` and
`MEMORY` follow it. The journal is the rollback map.

## 5. Rollback by default

Before any change outside the working copy (configs, binaries, ports,
launchd, `~/.dsh`, `~/.hermes`), the agent takes a snapshot — branch, bundle
or file copy — and records the exact rollback command in the journal. The
pinned `releases/` binaries and every `ladder-native.prev-*` are never
touched (ladder law).

## 6. Sandbox for risk

Unfamiliar scripts, installers, and tests that reach the network run in a
test environment without combat keys (the `DEMO_NO_DB` pattern). The vault
(`~/.t27-vault/load.sh`) is sourced only when the task genuinely needs the
real credentials; otherwise empty-env sandboxes are the default.

## 7. Preconditions for long unattended cycles

- A model key that is **not** compromised (until the GLM rotation lands,
  unattended cycles stay short and supervised).
- `STOP` file absent.
- Locks acquired for every shared resource the task will touch.
- The verifiable done-condition written into the first journal line.

## 8. Checklist: routine (no GO)

Reading, writing, local commits, tests, snapshots, evidence collection,
builds, dependency installs inside a sandbox, journal and lock bookkeeping,
answering questions with sources.

## 9. Checklist: GO required

`GO: push <repo>` · `GO: merge <branch>` · `GO: deploy <target>` ·
`GO: publish <release>` · `GO: rotate <key>` · `GO: message <recipient>` ·
`GO: spend <amount>` · deleting anything outside the working repo ·
`GO: install <agent-cli>` when it needs owner credentials.
