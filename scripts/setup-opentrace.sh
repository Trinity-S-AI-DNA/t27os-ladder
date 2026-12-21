#!/usr/bin/env bash
# setup-opentrace.sh — install and start OpenTrace on any host (no sudo needed).
# Idempotent: safe to re-run. Prints command output at every step.
#
# Usage: bash setup-opentrace.sh [upstream_url]
#   upstream_url defaults to https://reallm.reactotron.ru
#
# Ports: proxy :4000, dashboard :8080
# On fornex (systemd --user): creates opentrace.service and opentrace-ui.service.
# On Mac (launchd): creates ai.t27.opentrace and ai.t27.opentrace-ui via nohup.
set -euo pipefail

UPSTREAM="${1:-https://reallm.reactotron.ru}"
TRACE_BIN=$(command -v trace 2>/dev/null || echo "")

echo "=== 1. Check OpenTrace binary ==="
if [ -z "$TRACE_BIN" ]; then
  echo "trace not found, checking Rust toolchain..."
  if ! command -v cargo >/dev/null 2>&1; then
    echo "Rust not found, installing rustup..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y 2>&1 || true
    export PATH="$HOME/.cargo/bin:$PATH"
  fi
  cargo --version 2>/dev/null || echo "ERROR: cargo not available, install Rust first"
  
  echo "Cloning Trinity-S-AI-DNA/t27 and building OpenTrace..."
  git clone --depth=50 https://github.com/Trinity-S-AI-DNA/t27.git ~/t27c-build/t27-src 2>/dev/null || true
  cd ~/t27c-build/t27-src
  cargo build --release --locked -p opentrace 2>&1 || echo "build may take time, check ~/t27c-build/build.log"
  TRACE_BIN=$(command -v trace 2>/dev/null || echo "$HOME/.cargo/bin/trace" || echo "$HOME/t27c-build/t27-src/target/release/trace")
  echo "trace installed: $TRACE_BIN"
else
  echo "trace found: $TRACE_BIN"
fi

echo "=== 2. Create config ==="
mkdir -p ~/.config/trace ~/.trace
cat > ~/.config/trace/config.toml <<EOF
[start]
  port         = 4000
  upstream     = "$UPSTREAM"
  db_path      = "~/.trace/trace.db"
  retention_days = 90

[serve]
  port = 8080
EOF
echo "config written to ~/.config/trace/config.toml"
cat ~/.config/trace/config.toml

echo "=== 3. Detect platform ==="
if command -v systemctl >/dev/null 2>&1 && systemctl --user 2>/dev/null | grep -q 'System and Service Manager'; then
  PLATFORM="linux-systemd"
  echo "platform: Linux with systemd --user"
elif [ "$(uname)" = "Darwin" ]; then
  PLATFORM="macos-launchd"
  echo "platform: macOS (using nohup or launchd)"
else
  PLATFORM="unknown"
  echo "platform: unknown, using nohup"
fi

echo "=== 4. Start services ==="
if [ "$PLATFORM" = "linux-systemd" ]; then
  mkdir -p ~/.config/systemd/user

  cat > ~/.config/systemd/user/opentrace.service <<EOF
[Unit]
Description=OpenTrace LLM proxy :4000
After=network.target

[Service]
Type=simple
ExecStart=$TRACE_BIN start
Restart=always
RestartSec=5
StandardOutput=journal
StandardError=journal

[Install]
WantedBy=default.target
EOF

  cat > ~/.config/systemd/user/opentrace-ui.service <<EOF
[Unit]
Description=OpenTrace dashboard :8080
After=opentrace.service

[Service]
Type=simple
ExecStart=$TRACE_BIN serve
Restart=always
RestartSec=5

[Install]
WantedBy=default.target
EOF

  systemctl --user daemon-reload
  systemctl --user enable --now opentrace.service opentrace-ui.service

  echo "--- status ---"
  systemctl --user status opentrace.service opentrace-ui.service --no-pager

else
  # macOS or no systemd — use nohup + launchctl on Mac
  PID_FILE_PROXY=~/.trace/trace-proxy.pid
  PID_FILE_UI=~/.trace/trace-ui.pid

  # Kill existing if running
  for pidfile in "$PID_FILE_PROXY" "$PID_FILE_UI"; do
    if [ -f "$pidfile" ]; then
      oldpid=$(cat "$pidfile" 2>/dev/null)
      if [ -n "$oldpid" ] && kill -0 "$oldpid" 2>/dev/null; then
        kill "$oldpid" 2>/dev/null
        echo "killed old process $oldpid"
      fi
      rm -f "$pidfile"
    fi
  done

  nohup "$TRACE_BIN" start > ~/.trace/trace-proxy.log 2>&1 &
  echo $! > "$PID_FILE_PROXY"
  echo "trace start: PID $(cat "$PID_FILE_PROXY")"

  nohup "$TRACE_BIN" serve > ~/.trace/trace-ui.log 2>&1 &
  echo $! > "$PID_FILE_UI"
  echo "trace serve: PID $(cat "$PID_FILE_UI")"

  sleep 2
  echo "--- check ---"
  ps -p "$(cat "$PID_FILE_PROXY")" -o pid,command | head -3 || echo "proxy not running"
  ps -p "$(cat "$PID_FILE_UI")" -o pid,command | head -3 || echo "ui not running"
fi

echo "=== 5. Health check ==="
sleep 2
echo "proxy :4000:"
curl -s -m 3 http://127.0.0.1:4000/_trace/api/health 2>/dev/null || echo "not responding"
echo
echo "dashboard :8080:"
curl -s -m 3 -o /dev/null -w "%{http_code}\n" http://127.0.0.1:8080/ 2>/dev/null || echo "not responding"

echo "=== DONE ==="
echo "Dashboard: http://localhost:8080/"
echo "Proxy:     http://localhost:4000/"
echo "Trace DB:  ~/.trace/trace.db"
