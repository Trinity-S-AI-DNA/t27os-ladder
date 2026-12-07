# KNOWN GOOD -- T27 Ladder (host binary `~/.t27os/bin/ladder-native`)

Owner release record, 2026-11-22 / 2026-11-23. The ladder is the host binary
that `ai.t27.ladder` serves on 127.0.0.1:3131; the T27 OS app release
(`specs/t27os/release.t27`) is a different thing and does not cover it.

## Current known good (live on 3131)

| Field | Value |
|---|---|
| Release name | `t27os-ladder-8mib-timeouts` (swap 5) |
| Source commit | `01a2598cbf59` (PR #14232: idle 90 s + max-time 600 s) |
| Binary sha256 | `d6e90ddbe6e2b5ed11360c8c00e37696d5ebaa436c48c273660598b461f915f9` |
| Binary path | `~/.t27os/bin/ladder-native` |
| Link flags | `-stack_size 0x1000000` (16 MiB main stack, `otool` 16777216) |
| Caps | request 512 KiB / reply 8 MiB |
| Rollback (one step) | `~/.t27os/bin/ladder-native.prev-ccbde9e` |
| Measured | 3131 LISTEN; `/health` 200; live DSH call `rung=zai status=200` past the old 90 s cut |

## Named releases in the rollback chain

| Release name | Commit | Binary sha256 (full) | Caps | Binary in the chain | Evidence |
|---|---|---|---|---|---|
| `t27os-ladder-512k-caps` | `1c44061f12` | `905266dbb73bcd930ff048fda7c30ec0758de05315c855745c08b64783bc67a5` | request 512 KiB / reply 512 KiB | `ladder-native.prev-1c44061` | `~/.t27os/ladder-smoke-2026-11-22.txt` (swap 3) |
| `t27os-ladder-8mib-replies` | `ccbde9e630` | `9db33a7781c52bef143905e51cb640ebd9792d13dc8d0a3ccfb2b968b7be0d76` | request 512 KiB / reply 8 MiB | `ladder-native.prev-ccbde9e` | same file (swap 4) |
| `t27os-ladder-8mib-timeouts` | `01a2598cbf59` | `d6e90ddbe6e2b5ed11360c8c00e37696d5ebaa436c48c273660598b461f915f9` | request 512 KiB / reply 8 MiB, idle 90 s / max-time 600 s | `ladder-native` (LIVE) | same file (swap 5) |
| `t27os-ladder-512k-req` | `d1ab6a7844` | `a5b9bde3b32874c21c3c6737bb7b3fc8ed654139083aaffc297118832d60eccb` | request 512 KiB / reply 24 KiB | `ladder-native.prev-d1ab6a7` | same file (swap 2) |

`AUTO = VERIFIED` for `t27os-ladder-512k-caps` (owner retest in a new DSH chat,
2026-11-22) and for every later build in the chain.

## How to roll back

```text
launchctl bootout gui/$(id -u)/ai.t27.ladder
cp ~/.t27os/bin/ladder-native.prev-1c44061 ~/.t27os/bin/ladder-native
launchctl bootstrap gui/$(id -u) ~/Library/LaunchAgents/ai.t27.ladder.plist
curl -s http://127.0.0.1:3131/health
```

Never delete a `ladder-native.prev-*` file: the chain IS the rollback path.

## What this record does NOT do

- It does not remove the `dsh.json` plaintext-key risk (six keys still need
  delete/redact and rotation -- a separate owner gate).
- It does not stop a future merge from breaking the caps. That needs pinned
  regression tests in the repo and a check before the next swap (committed
  on branch `ladder-caps/lane` at `702387c1b`, landing pending; the spec
  home is `specs/t27os/`).
- It is not a monitor. After every swap: watch `/health`, 502/503, latency
  and upstream errors.

## Addendum 2026-12-06 -- consolidation and live-binary drift

- Consolidated 2026-12-06: the canonical copy of this ledger is now
  `~/t27os-ladder/ledger/KNOWN_GOOD.md` in the `t27os-ladder` repository;
  `~/.t27os/releases/KNOWN_GOOD.md` stays as a pointer for the rollback path.
- Drift finding (measured 2026-12-06, `shasum -a 256 ~/.t27os/bin/ladder-native`):
  the live binary hashes
  `9a82c47ac34434bdec9d65d2349f6a432ea56d8c7638379ff08d7cd03c54a1c3`
  (153,328 bytes, file dated 2026-12-04). The value matches no row above and
  is not the recorded swap-5 build (`d6e90ddb...`). Until that build is
  identified and re-recorded, treat `ladder-native` itself as unrecorded and
  use the chain binaries (`prev-ccbde9e`, `prev-1c44061`, ...) as the only
  known-good rollback targets.
- Re-check 2026-12-06: `/health` answered 200 (nvidia ok, zai ok, openrouter
  and ollama refused as expected, `last_good` nvidia); the pinned local
  checks passed 11/11 (untracked script, kept out of the repository per the
  only-t27 law).
