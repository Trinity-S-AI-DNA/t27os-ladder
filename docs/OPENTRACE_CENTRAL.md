# OpenTrace central setup (VPS) — corrected

One OpenTrace per provider on the VPS, all clients route through it.
OpenTrace is the Rust project `jmamda/OpenTrace` (binary `trace`), NOT part of `t27`.

## Corrections from the earlier draft (owner review, 2026-12-21)

| Earlier (wrong) | Correct |
|---|---|
| `cargo build -p opentrace` in `t27` | `cargo build --release` in `jmamda/OpenTrace`; binary is `target/release/trace` |
| one `config.toml` for all three services | per-service config: `TRACE_PORT` / `TRACE_UPSTREAM` env in each unit, or a per-service `.trace.toml` in its own working dir (priority: flags > env > file) |
| `db_path` key | not a documented key — remove it |
| `redact_fields = ["Authorization"]` | documented form is `redact_fields = ["messages"]`; `Authorization` is not written into bodies, verify after start. Whether to redact message content is the owner's decision |
| unit ExecStart `~/.cargo/bin/trace` | `~/.local/bin/trace` (copy of `target/release/trace`, or `cargo install --path .`) |
| `http://130.17.9.230:4001` from clients | loopback only by default. Use SSH tunnel or WireGuard/Tailscale IP + firewall. Never public HTTP: API keys pass through |
| systemd --user without session | `loginctl enable-linger $USER` |

## Build on the VPS (never on Mac)

```bash
ssh symbiotic-team2
cargo --version || (curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y && . ~/.cargo/env)

mkdir -p ~/opentrace-build && cd ~/opentrace-build
git clone --depth=50 https://github.com/jmamda/OpenTrace.git
cd OpenTrace
git rev-parse HEAD > ~/opentrace-build/build-sha.txt   # fix the source SHA
nohup cargo build --release > ~/opentrace-build/build.log 2>&1 &
# wait: tail -f ~/opentrace-build/build.log  (do not poll from the agent session)

# after it finishes:
ls -la target/release/trace
sha256sum target/release/trace
mkdir -p ~/.local/bin && cp target/release/trace ~/.local/bin/trace
```

## Three instances

| Instance | Port | Upstream |
|---|---|---|
| deepseek | 4001 | `https://api.deepseek.com` |
| nvidia | 4002 | `https://integrate.api.nvidia.com` |
| anthropic | 4003 | `https://api.anthropic.com` |

Verify each base URL against the provider's docs before starting.

Per-instance directory layout: `~/opentrace/<name>/` with its own working dir.
Port and upstream are given in the unit via `Environment=`, so the shared config file
(if any) never decides the port.

`~/.config/trace/config.toml` (shared defaults only):

```toml
[start]
  retention_days = 30
  budget_alert_usd = 100
  # redact_fields = ["messages"]   # owner decision: redacting message content
                                   # makes traces useless for debugging
```

`~/opentrace/deepseek/.trace.toml`:

```toml
[start]
  port     = 4001
  upstream = "https://api.deepseek.com"
```

systemd unit `~/.config/systemd/user/opentrace-deepseek.service`:

```ini
[Unit]
Description=OpenTrace DeepSeek proxy :4001
After=network.target

[Service]
Type=simple
WorkingDirectory=%h/opentrace/deepseek
ExecStart=%h/.local/bin/trace start
Environment=TRACE_PORT=4001
Environment=TRACE_UPSTREAM=https://api.deepseek.com
Restart=always
RestartSec=5

[Install]
WantedBy=default.target
```

Repeat for `nvidia` (4002) and `anthropic` (4003). Then:

```bash
loginctl enable-linger $USER
systemctl --user daemon-reload
systemctl --user enable --now opentrace-deepseek opentrace-nvidia opentrace-anthropic
systemctl --user status opentrace-deepseek --no-pager
```

Dashboard: `trace serve` reads all DBs (one port, e.g. 8080), or run one `trace serve`
per instance DB.

## Network

- Proxy binds `127.0.0.1` by default. Keep it that way.
- Remote clients reach it through an SSH tunnel (`ssh -L 4001:127.0.0.1:4001 symbiotic-team2 -N`)
  or a WireGuard/Tailscale address; firewall 4001–4003 to that interface only.
- No public HTTP: every request carries your API keys.

## Client wiring (Mac first, then others one by one)

`~/.config/opencode/opencode.json`:

```json
{
  "provider": {
    "deepseek": {
      "options": {
        "baseURL": "http://localhost:4001/v1",
        "headers": { "x-trace-agent": "opencode", "x-trace-tag": "macbook-pro" }
      }
    },
    "nvidia": {
      "options": {
        "baseURL": "http://localhost:4002/v1",
        "headers": { "x-trace-agent": "opencode", "x-trace-tag": "macbook-pro" }
      }
    },
    "anthropic": {
      "options": {
        "baseURL": "http://localhost:4003/v1",
        "headers": { "x-trace-agent": "opencode", "x-trace-tag": "macbook-pro" }
      }
    }
  }
}
```

`localhost` here means the SSH tunnel to the VPS. Each computer gets its own
`x-trace-tag`. Connect computers one at a time and confirm each appears in
`trace query` / the dashboard before wiring the next.

## Verification

```bash
# on VPS
curl -s -m 3 http://127.0.0.1:4001/_trace/api/health
curl -s -m 3 http://127.0.0.1:4002/_trace/api/health
curl -s -m 3 http://127.0.0.1:4003/_trace/api/health
trace query | head -20
trace agents
```

After a client request, the row must show the client's `x-trace-agent` and
`x-trace-tag`. Also verify the API key does not appear in the DB or logs.
