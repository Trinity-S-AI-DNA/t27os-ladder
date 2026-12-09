# t27os-ladder-512k-caps -- KNOWN GOOD RELEASE

Canonical home: `~/t27os-ladder/ledger/t27os-ladder-512k-caps.md` (this file).
A pointer-only copy lives at `~/.t27os/releases/t27os-ladder-512k-caps.md`.

The named release the owner asked to wrap: a fixed, reproducible working point
of the T27 Ladder, not "one more merge". It answers "which ladder version is
running and how do I get it back if something breaks".

Updated 2026-12-06: consolidated into the `t27os-ladder` repository. The
identity values below are unchanged from the 2026-11-22 record.

| Field | Value |
|---|---|
| Release name | `t27os-ladder-512k-caps` |
| Source commit | `1c44061f12` (verified in `~/t27` on 2026-12-06: `git cat-file -t` = commit) |
| Binary sha256 | `905266dbb73bcd930ff048fda7c30ec0758de05315c855745c08b64783bc67a5` |
| Binary in the chain | `~/.t27os/bin/ladder-native.prev-1c44061` (the live binary has moved on; see KNOWN_GOOD.md) |
| Binary in this repo | `releases/t27os-ladder-512k-caps/ladder-native` (136,752 bytes, same sha256, mode 0755) |
| Source spec snapshot | `components/ladder/specs/ladder_serve.1c44061f12.t27` -- `REQ_CAP = 524288` (line 103), `REPLY_CAP = 524288` (line 108), read from the release commit itself |
| Request cap | 512 KiB (`REQ_CAP = 524288`) |
| Reply cap | 512 KiB (`REPLY_CAP = 524288`) |
| AUTO | VERIFIED -- owner retest in a new DSH chat, 2026-11-22 |
| Evidence | `evidence/ladder-smoke-2026-11-22.txt` (copy of `~/.t27os/ladder-smoke-2026-11-22.txt`, swap 3 block) |
| Rollback (one step back) | `~/.t27os/bin/ladder-native.prev-d1ab6a7` (`a5b9bde3b32874c2...`) |
| Pinned checks | ran locally on 2026-12-06 from an untracked script, 11/11 pass; kept out of the repository per the only-t27 law. The `.t27` lane spec (`specs/t27os/ladder_caps_regression.t27` in `~/t27`) is committed at `702387c1b` on branch `ladder-caps/lane` (5 tests + 2 invariants green on 2026-12-06); landing to master is pending |

## What it buys

- **Reproducibility:** commit + full sha256 restore exactly this build; the
  binary and the release-commit spec snapshot now also live in this repo.
- **Rollback:** the previous binary is kept; no guessing which version ran.
- **Regression protection:** the caps, streaming, AUTO and the NVIDIA / Z.AI
  smokes are the pinned baseline. The pins ran on 2026-12-06, 11/11 pass
  (binary sha256 vs ledger, cap constants vs the release-commit spec
  snapshot, `ST_TOO_LARGE` path, chain manifest, live `/health` 200, rungs,
  no key-like strings). The executable pins live in an untracked local
  script; the `.t27` lane spec is committed on branch `ladder-caps/lane`
  at `702387c1b` (landing to master pending).
- **Clear errors:** an oversized reply answers an explicit `502 reply too
  large`, not a generic 503 (`ST_TOO_LARGE` path in the spec snapshot).
- **Operational baseline:** health 200, long stream 50,429 bytes / 200, small
  AUTO 200 and the Z.AI smoke are recorded in the evidence file.
- **Clean workaround exit:** the NVIDIA-minimax-direct workaround is no longer
  needed; AUTO is verified in a new DSH chat.

## What it does not buy

- Plaintext-key risk stays, refreshed 2026-12-06: no `dsh.json` was found
  under `~/.dsh` (find, maxdepth 4), so the 2026-11-22 wording is superseded.
  The live risk is `~/.dsh/render-local.env` (7 assignments, including
  GLM_API_KEY, GLM_API_KEYS, RENDER_API_KEY), `~/.dsh/nvidia-local.env`
  (5 assignments) and `~/.dsh/provider-notes/pangolin-api-key` (a key file by
  name). Delete/redact and rotation remain a separate owner gate; values were
  never read or printed during this consolidation.
- A future merge can still break the caps. The 2026-12-06 local pins hold
  today, but they ran from an untracked script: the `.t27`-side check before
  the next swap is still a lane in `~/t27` (only-t27 law: authored code in
  the t27 family is `.t27` only).
- It is not a monitor: watch `/health`, 502/503, latency and upstream errors
  after every swap.

## Verified on 2026-12-06 (this consolidation)

- Chain re-hashed: every recorded chain entry matches its
  `ladder-native.prev-*` file byte-for-byte (`releases/CHAIN_SHA256SUMS`).
- Caps read from source: `1c44061f12:specs/t27os/ladder_serve.t27` has
  `REQ_CAP = 524288` and `REPLY_CAP = 524288`.
- Live health on 127.0.0.1:3131 answered 200: nvidia ok (4 keys) and zai ok
  (5 keys) wired; openrouter and ollama refused, not wired; last_good nvidia.
- Drift finding: RESOLVED 2026-12-09 -- the live `~/.t27os/bin/ladder-native`
  (sha256 `9a82c47ac34434bd...`, dated 2026-12-04) is identified as the build
  of commit `1b51ee8c621` (`t27os-ladder-reqcap-4mib`, swap 6); see the
  KNOWN_GOOD.md addendum 2026-12-09. This release stays the pinned
  regression baseline but is no longer the live build.
