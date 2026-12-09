# KNOWN GOOD -- T27 Ladder (host binary `~/.t27os/bin/ladder-native`)

Owner release record, 2026-11-22 / 2026-11-23. The ladder is the host binary
that `ai.t27.ladder` serves on 127.0.0.1:3131; the T27 OS app release
(`specs/t27os/release.t27`) is a different thing and does not cover it.

## Current known good (live on 3131)

| Field | Value |
|---|---|
| Release name | `t27os-ladder-reqcap-4mib` (swap 6) |
| Source commit | `1b51ee8c621e572299c2eb5cb697d1a3faaa2771` (branch `ladder-reqcap-8m`: REQ_CAP 512 KiB -> 4177920, arena onto main frame) |
| Binary sha256 | `9a82c47ac34434bdec9d65d2349f6a432ea56d8c7638379ff08d7cd03c54a1c3` |
| Binary path | `~/.t27os/bin/ladder-native` |
| Caps | request 4177920 (4 MiB minus framing) / reply 8 MiB; idle 90 s / CALL_MAX_MS 600 s inherited from swap 5 |
| Rollback (one step) | `~/.t27os/bin/ladder-native.prev-unknown-d6e90dd` (swap 5, `t27os-ladder-8mib-timeouts`) |
| Measured | 3131 LISTEN (pid live); `/health` 200 nvidia+zai wired; 600 KiB request -> 200 (above the old 512 KiB cap, as designed); pinned checks 11/11 -- see addendum 2026-12-09 |

## Named releases in the rollback chain

| Release name | Commit | Binary sha256 (full) | Caps | Binary in the chain | Evidence |
|---|---|---|---|---|---|
| `t27os-ladder-512k-caps` | `1c44061f12` | `905266dbb73bcd930ff048fda7c30ec0758de05315c855745c08b64783bc67a5` | request 512 KiB / reply 512 KiB | `ladder-native.prev-1c44061` | `~/.t27os/ladder-smoke-2026-11-22.txt` (swap 3) |
| `t27os-ladder-8mib-replies` | `ccbde9e630` | `9db33a7781c52bef143905e51cb640ebd9792d13dc8d0a3ccfb2b968b7be0d76` | request 512 KiB / reply 8 MiB | `ladder-native.prev-ccbde9e` | same file (swap 4) |
| `t27os-ladder-8mib-timeouts` | `01a2598cbf59` | `d6e90ddbe6e2b5ed11360c8c00e37696d5ebaa436c48c273660598b461f915f9` | request 512 KiB / reply 8 MiB, idle 90 s / max-time 600 s | `ladder-native.prev-unknown-d6e90dd` | same file (swap 5) |
| `t27os-ladder-reqcap-4mib` | `1b51ee8c621` | `9a82c47ac34434bdec9d65d2349f6a432ea56d8c7638379ff08d7cd03c54a1c3` | request 4177920 / reply 8 MiB, idle 90 s / max-time 600 s | `ladder-native` (LIVE) | `evidence/ladder-smoke-2026-12-09.txt` (swap 6) |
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

## Addendum 2026-12-09 -- drift resolved, live build recorded (swap 6)

- The 2026-12-06 drift finding is CLOSED. The live `ladder-native`
  (`9a82c47a...`, 153,328 bytes, file dated 2026-12-04 13:03) is the build of
  commit `1b51ee8c621e572299c2eb5cb697d1a3faaa2771` (branch
  `ladder-reqcap-8m`, "ladder_serve: REQ_CAP 512 KiB -> 4177920, arena onto
  main frame", committed 2026-12-04 11:36 +0700). Recorded above as
  `t27os-ladder-reqcap-4mib` (swap 6).
- Identification evidence: the commit's spec sets `REQ_CAP = 4177920` and
  `REPLY_CAP = 8388608`; the live binary carries the literal
  `"reply too large" ... "cap":8388608` string (REPLY_CAP matches) and a
  live 600 KiB request answered 200 -- impossible under the old 512 KiB
  REQ_CAP and consistent only with the post-`1b51ee8c6` spec. File mtime
  (Dec 4 13:03) falls two hours after the commit timestamp. No other
  ladder_serve.t27 commit exists between swap 5 (`01a2598cbf59`) and
  `1b51ee8c6` (`git log --all`).
- Same-day live smoke (2026-12-09): `/health` 200 (nvidia 4 keys ok, zai 5
  keys ok, openrouter/ollama refused as expected); 600 KiB AUTO request ->
  200 (upstream answered, `finish_reason:length` on a 4-token probe);
  pinned regression checks in `tests/regression.mjs` -> 11/11 PASS.
- The swap-5 binary stays in the chain as
  `ladder-native.prev-unknown-d6e90dd` and is the one-step rollback target;
  "unknown" in its filename is historical, the hash `d6e90ddb...` is swap 5.
- `t27os-ladder-512k-caps` remains the pinned named release and regression
  baseline (tests/regression.mjs); it is NOT the live build and rolling back
  to it also reverts REQ_CAP to 512 KiB and loses the idle/max-time fixes.
