# T27 Ladder + GODMODE kit -- install on another computer

Version `1.0.0`. Built 2026-11-24 on macOS arm64 from the owner's t27
repository (`Trinity-S-AI-DNA/t27`), from the ladder specs
`specs/t27os/ladder.t27` and `specs/t27os/ladder_serve.t27`.

This kit is the T27 side of the DSH installation: the provider ladder that
answers every model call, and the GODMODE operating rules that the DSH agent
runs under. The DSH runtime itself is a separate kit
(`dsh-release-0.2.2-alpha.2`).

## What is in the kit

| Path | What it is |
| --- | --- |
| `ladder/ladder-native` | the ladder binary, Mach-O arm64, sha256 `d6e90ddbe6e2b5ed11360c8c00e37696d5ebaa436c48c273660598b461f915f9` |
| `ladder/ai.t27.ladder.plist.template` | launchd service definition; `__HOME__` is your home directory |
| `ladder/KNOWN_GOOD.md` | the release chain, the rollback path, how the ladder serves |
| `dsh/t27-godmode.patch.yml` | DSH profile overlay: the ladder routes, the default model, the permission preset |
| `dsh/GODMODE.md` | the operating rules; installed as `$DSH_HOME/AGENTS.md` |
| `verify.sh` | the smoke test |
| `SHA256SUMS` | sha256 of every file in the kit |

No credential, key value or session state is in this kit. The ladder reads
provider keys from the target machine's own macOS Keychain.

## Requirements

- macOS on Apple silicon (the binary is `Mach-O 64-bit executable arm64`).
- Node.js >= 24.9 and the DSH kit installed (`dsh` on PATH).
- Provider keys in the macOS Keychain, under service `ai.t27.os`.

## Step 1 -- verify the kit

```sh
cd /path/to/t27-ladder-godmode-v1.0.0
shasum -a 256 -c SHA256SUMS
```

Every line must read `OK`.

## Step 2 -- install the ladder

```sh
mkdir -p ~/.t27os/bin
cp ladder/ladder-native ~/.t27os/bin/ladder-native
chmod 755 ~/.t27os/bin/ladder-native

sed "s|__HOME__|$HOME|g" ladder/ai.t27.ladder.plist.template \
  > ~/Library/LaunchAgents/ai.t27.ladder.plist

launchctl bootstrap gui/$(id -u) ~/Library/LaunchAgents/ai.t27.ladder.plist
```

The service binds `127.0.0.1:3131` only. Do not expose it publicly.

Check it:

```sh
curl -s http://127.0.0.1:3131/health
```

The first answer takes a few seconds: the ladder probes its rungs at start.
A healthy answer looks like this (measured on the source machine, 2026-11-24):

```json
{"ok":true,"rungs":["nvidia","zai","openrouter","ollama"],"detail":[...]}
```

## Step 3 -- put the provider keys in the Keychain

The ladder never reads a key from a file and never prints one. It asks the
macOS Keychain, service `ai.t27.os`, one item per key: the account is the
provider name (`nvidia`, `zai`, `openrouter`), and the second and later keys of
the same provider are `nvidia#2`, `nvidia#3`, ... `nvidia#8`.

Put a key in without putting it in your shell history:

```sh
read -s -p "nvidia key: " K; echo
security add-generic-password -U -s ai.t27.os -a nvidia -w "$K"
unset K
```

Repeat for `zai` and `openrouter` when you have keys for them. `ollama` needs
none: it is the local rung.

Check which providers hold a key (this prints names only, never values):

```sh
for p in nvidia zai openrouter; do
  printf "%-12s " "$p"
  security find-generic-password -s ai.t27.os -a "$p" >/dev/null 2>&1 \
    && echo present || echo absent
done
```

Without a key the ladder still starts and still answers `/health`; that rung is
simply unwired and the ladder moves to the next one.

## Step 4 -- install the GODMODE rules and the profile overlay

```sh
mkdir -p ~/.dsh
cp dsh/GODMODE.md ~/.dsh/AGENTS.md
```

`$DSH_HOME/AGENTS.md` is the user-global instruction file the DSH agent
instructions plugin loads, so every session starts with the GODMODE rules in
context.

The profile overlay is not copied into the profile: it is applied as an extra
patch layer, so the profile stays reproducible and the overlay stays auditable.

```sh
dsh --profile web --patch /path/to/t27-ladder-godmode-v1.0.0/dsh/t27-godmode.patch.yml web
```

The overlay sets three things:

| Entry | Change |
| --- | --- |
| `llm-pi-ai` | the provider map: `t27-ladder`, `auto`, plus the direct `nvidia` and `zai` routes, all by environment-variable or keychain reference |
| `agent-default-model` | `provider: t27-ladder`, `model: glm-5.3-flash` -- the ladder, not the official DeepSeek route the shipped profile defaults to |
| `permission` | `defaultPreset: danger-full-access` (sandbox `danger-full-access`, approval `never`) |

Inspect the composed tree without booting anything:

```sh
dsh --profile web --patch /path/to/dsh/t27-godmode.patch.yml --dump-config
```

For a permanent overlay, add the same `--patch` path to whatever starts the web
service, or copy the file to `$DSH_HOME/profiles/web/` and merge it by hand --
but keep it a separate file: the profile layer is the audited copy, the overlay
is the shipped one.

## Step 5 -- run the smoke test

```sh
cd /path/to/t27-ladder-godmode-v1.0.0
./verify.sh
```

It starts the ladder on port 31311 (never on the production 3131), asks it for
`/health`, stops it, and then checks that the DSH overlay composes and that the
GODMODE instructions are installed.

## Notes

- The ladder serves one request at a time. A long model call occupies the
  single worker, and `/health` queues behind it; that is the design, not a hang.
- The ladder's reply cap is 8 MiB and its request cap is 512 KiB.
- The automatic rotation walks free rungs only. A paid rung is never selected
  automatically.
- On Linux the ladder sources exist in the t27 repository, but this kit ships
  the macOS arm64 binary only.
