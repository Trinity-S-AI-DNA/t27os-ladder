# Ladder release chain and rollback

The binary in this kit is one link of the owner's live ladder chain. The chain
IS the rollback path: never delete a `ladder-native.prev-*` file.

## The link shipped here

| Release name | Commit | Binary sha256 | Caps | File |
|---|---|---|---|---|
| `t27os-ladder-8mib-timeouts` | `01a2598cbf59` | `d6e90ddbe6e2b5ed11360c8c00e37696d5ebaa436c48c273660598b461f915f9` | request 512 KiB / reply 8 MiB, idle 90 s / max-time 600 s | `ladder-native` |

The file in this kit is byte-identical to the owner's live binary
(`~/.t27os/bin/ladder-native`, verified by sha256 on 2026-11-24).

## The chain before it

| Release name | Commit | Binary sha256 | Caps |
|---|---|---|---|
| `t27os-ladder-512k-caps` | `1c44061f12` | `905266dbb73bcd930ff048fda7c30ec0758de05315c855745c08b64783bc67a5` | request 512 KiB / reply 512 KiB |
| `t27os-ladder-8mib-replies` | `ccbde9e630` | `9db33a7781c52bef143905e51cb640ebd9792d13dc8d0a3ccfb2b968b7be0d76` | request 512 KiB / reply 8 MiB |
| `t27os-ladder-512k-req` | `d1ab6a7844` | `a5b9bde3b32874c21c3c6737bb7b3fc8ed654139083aaffc297118832d60eccb` | request 512 KiB / reply 24 KiB |

## Rollback on the target machine

```text
launchctl bootout gui/$(id -u)/ai.t27.ladder
cp ~/.t27os/bin/ladder-native.prev-<commit> ~/.t27os/bin/ladder-native
launchctl bootstrap gui/$(id -u) ~/Library/LaunchAgents/ai.t27.ladder.plist
curl -s http://127.0.0.1:3131/health
```

## How the ladder serves

- Binds `127.0.0.1` only, on port `3131` (override with the `LADDER_PORT`
  environment value).
- Rung order: `nvidia` -> `zai` -> `openrouter` -> `ollama` (local last). The
  automatic rotation walks free rungs only.
- Provider keys come from the macOS Keychain: service `ai.t27.os`, account =
  provider name (`nvidia`, `nvidia#2`, `zai`, `openrouter`); the ladder never
  prints a key.
- One request at a time: a long call occupies the single worker, and `/health`
  queues behind it. The first `/health` after a start also takes a few seconds,
  because the ladder probes its rungs first.
- The reply cap is 8 MiB; a larger upstream reply answers an explicit 502 and
  does not mark the rung unreachable.

## Provenance

- Specs: `specs/t27os/ladder.t27` and `specs/t27os/ladder_serve.t27` in the
  t27 repository (`Trinity-S-AI-DNA/t27`).
- Build: `t27b build specs/t27os/ladder_serve.t27 --macho`, linked with
  `ld -arch arm64 -e _main -lSystem`.
- Key manager: `specs/t27os/keys.t27` (the one key manager; storage is the
  macOS Keychain, never a file and never the repository).
