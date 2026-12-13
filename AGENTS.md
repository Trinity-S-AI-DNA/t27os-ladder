# AGENTS.md -- t27os-ladder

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
