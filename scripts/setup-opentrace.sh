#!/usr/bin/env bash
# setup-opentrace.sh — install and start OpenTrace on this host using the
# native Rust binary at servers/opentrace/trace.
#
# No Node.js and no build step: OpenTrace (jmamda/OpenTrace, binary `trace`) is
# a self-contained Mach-O (macOS) or ELF (Linux) executable. The launchd /
# systemd units below point straight at that binary, so nothing shells out to
# node or npm at runtime.
#
# The binary is arch-specific and NOT committed to git. Before running, place
# the binary for THIS host at servers/opentrace/trace. See
# docs/OPENTRACE_SETUP.md ("Получение бинарника") for how to obtain it.
# Idempotent. Prints command output at every step.
#
# Usage: bash setup-opentrace.sh [upstream_url]
#   upstream_url defaults to https://reallm.reactotron.ru
#
# Ports: proxy :4000, dashboard :8080 (both on 127.0.0.1 only)
set -euo pipefail

UPSTREAM="${1:-https://reallm.reactotron.ru}"
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN="$REPO_ROOT/servers/opentrace/trace"

echo "=== 1. Native binary (no Node.js, no build) ==="
if [ ! -f "$BIN" ]; then
  echo "ERROR: OpenTrace binary not found: $BIN"
  echo
  echo "OpenTrace is the Rust project jmamda/OpenTrace (binary 'trace'). It is"
  echo "arch-specific and not committed to git. Place the binary for THIS host"
  echo "at:  $BIN"
  echo
  echo "  this host: $(uname -s)/$(uname -m)"
  echo "  See docs/OPENTRACE_SETUP.md for how to obtain the binary for this"
  echo "  architecture (it is arch-specific and not committed to git)."
  echo
  echo "Verify once placed:  file '$BIN' && shasum -a 256 '$BIN' && env -i '$BIN' --help"
  exit 1
fi
chmod +x "$BIN"
# Prove it runs standalone with an empty environment (no node in PATH/env).
if ! env -i "$BIN" --version >/dev/null 2>&1; then
  echo "ERROR: binary does not run standalone: $BIN"
  echo "Check arch matches this host ($(uname -s)/$(uname -m)): $(file "$BIN")"
  exit 1
fi
echo "binary: $BIN"
file "$BIN"
env -i "$BIN" --version

echo "=== 2. Config (127.0.0.1 only) ==="
mkdir -p "$HOME/.config/trace"
if [ ! -f "$HOME/.config/trace/config.toml" ]; then
  cat > "$HOME/.config/trace/config.toml" <<EOF
[start]
  port           = 4000
  bind           = "127.0.0.1"
  upstream       = "$UPSTREAM"
  retention_days = 30

[serve]
  port = 8080
EOF
  echo "config written: $HOME/.config/trace/config.toml"
else
  echo "config exists, leaving it: $HOME/.config/trace/config.toml"
fi
cat "$HOME/.config/trace/config.toml"

echo "=== 3. Start services (direct binary launch) ==="
if command -v systemctl >/dev/null 2>&1 && systemctl --user show-environment >/dev/null 2>&1; then
  echo "platform: systemd --user"
  loginctl enable-linger "$USER" 2>/dev/null || echo "enable-linger skipped (no polkit)"
  mkdir -p "$HOME/.config/systemd/user"
  cat > "$HOME/.config/systemd/user/opentrace.service" <<EOF
[Unit]
Description=OpenTrace LLM proxy :4000
After=network.target

[Service]
Type=simple
ExecStart=$BIN start
Restart=always
RestartSec=5

[Install]
WantedBy=default.target
EOF
  cat > "$HOME/.config/systemd/user/opentrace-ui.service" <<EOF
[Unit]
Description=OpenTrace dashboard :8080
After=opentrace.service

[Service]
Type=simple
ExecStart=$BIN serve
Restart=always
RestartSec=5

[Install]
WantedBy=default.target
EOF
  systemctl --user daemon-reload
  systemctl --user enable --now opentrace.service opentrace-ui.service
  systemctl --user status opentrace.service --no-pager | head -8
elif [ "$(uname)" = "Darwin" ]; then
  echo "platform: macOS (launchd)"
  mkdir -p "$HOME/Library/LaunchAgents" "$HOME/.local/var/log"
  cat > "$HOME/Library/LaunchAgents/ai.t27.opentrace.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>ai.t27.opentrace</string>
  <key>ProgramArguments</key>
  <array>
    <string>$BIN</string>
    <string>start</string>
  </array>
  <key>EnvironmentVariables</key>
  <dict>
    <key>LANG</key>
    <string>C.UTF-8</string>
    <key>PATH</key>
    <string>/usr/bin:/bin:/usr/sbin:/sbin</string>
    <key>HOME</key>
    <string>$HOME</string>
  </dict>
  <key>RunAtLoad</key>
  <true/>
  <key>KeepAlive</key>
  <true/>
  <key>StandardOutPath</key>
  <string>$HOME/.local/var/log/trace-proxy.log</string>
  <key>StandardErrorPath</key>
  <string>$HOME/.local/var/log/trace-proxy.log</string>
</dict>
</plist>
EOF
  cat > "$HOME/Library/LaunchAgents/ai.t27.opentrace-ui.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>ai.t27.opentrace-ui</string>
  <key>ProgramArguments</key>
  <array>
    <string>$BIN</string>
    <string>serve</string>
  </array>
  <key>EnvironmentVariables</key>
  <dict>
    <key>LANG</key>
    <string>C.UTF-8</string>
    <key>PATH</key>
    <string>/usr/bin:/bin:/usr/sbin:/sbin</string>
    <key>HOME</key>
    <string>$HOME</string>
  </dict>
  <key>RunAtLoad</key>
  <true/>
  <key>KeepAlive</key>
  <true/>
  <key>StandardOutPath</key>
  <string>$HOME/.local/var/log/trace-ui.log</string>
  <key>StandardErrorPath</key>
  <string>$HOME/.local/var/log/trace-ui.log</string>
</dict>
</plist>
EOF
  launchctl bootout gui/$(id -u)/ai.t27.opentrace 2>/dev/null || true
  launchctl bootout gui/$(id -u)/ai.t27.opentrace-ui 2>/dev/null || true
  launchctl bootstrap gui/$(id -u) "$HOME/Library/LaunchAgents/ai.t27.opentrace.plist"
  launchctl bootstrap gui/$(id -u) "$HOME/Library/LaunchAgents/ai.t27.opentrace-ui.plist"
else
  echo "platform: unknown; start manually: $BIN start & $BIN serve &"
fi

echo "=== 4. Health (lsof + curl) ==="
sleep 2
if command -v lsof >/dev/null 2>&1; then
  echo "-- listeners --"
  lsof -nP -iTCP:4000 -sTCP:LISTEN 2>/dev/null || echo "  :4000 not listening"
  lsof -nP -iTCP:8080 -sTCP:LISTEN 2>/dev/null || echo "  :8080 not listening"
fi
curl -s -m 3 -o /dev/null -w "proxy :4000 /v1/models -> %{http_code}\n" "http://127.0.0.1:4000/v1/models" || true
curl -s -m 3 -o /dev/null -w "dashboard :8080 -> %{http_code}\n" "http://127.0.0.1:8080/" || true
echo "=== DONE: dashboard http://localhost:8080/ ==="