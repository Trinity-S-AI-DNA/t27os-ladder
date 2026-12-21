#!/usr/bin/env bash
# setup-opentrace.sh — build and start OpenTrace on this host (no sudo).
# OpenTrace is the Rust project jmamda/OpenTrace; the binary is `trace`.
# Idempotent. Prints command output at every step.
#
# Usage: bash setup-opentrace.sh [upstream_url]
#   upstream_url defaults to https://reallm.reactotron.ru
#
# Ports: proxy :4000, dashboard :8080 (both on 127.0.0.1 only)
set -euo pipefail

UPSTREAM="${1:-https://reallm.reactotron.ru}"
BUILD_DIR="$HOME/opentrace-build"
SRC_DIR="$BUILD_DIR/OpenTrace"

echo "=== 1. Rust toolchain ==="
if ! command -v cargo >/dev/null 2>&1; then
  echo "cargo not found, installing rustup (user-local)..."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
  # shellcheck disable=SC1091
  . "$HOME/.cargo/env"
fi
cargo --version

echo "=== 2. Get the OpenTrace sources (jmamda/OpenTrace, Rust) ==="
mkdir -p "$BUILD_DIR"
if [ -d "$SRC_DIR/.git" ]; then
  git -C "$SRC_DIR" fetch --depth=1 origin
  git -C "$SRC_DIR" reset --hard origin/HEAD
else
  git clone --depth=1 https://github.com/jmamda/OpenTrace.git "$SRC_DIR"
fi
git -C "$SRC_DIR" rev-parse HEAD | tee "$BUILD_DIR/build-sha.txt"

echo "=== 3. Build (background-safe, long) ==="
(
  cd "$SRC_DIR"
  cargo build --release --locked > "$BUILD_DIR/build.log" 2>&1
  echo "build done: $(tail -1 "$BUILD_DIR/build.log")"
) || { echo "BUILD FAILED, see $BUILD_DIR/build.log"; tail -20 "$BUILD_DIR/build.log"; exit 1; }

BIN="$SRC_DIR/target/release/trace"
ls -la "$BIN"
shasum -a 256 "$BIN" 2>/dev/null || sha256sum "$BIN"

echo "=== 4. Install the binary ==="
mkdir -p "$HOME/.local/bin"
cp "$BIN" "$HOME/.local/bin/trace"
chmod +x "$HOME/.local/bin/trace"
export PATH="$HOME/.local/bin:$PATH"
trace --help | head -3

echo "=== 5. Config (127.0.0.1 only) ==="
mkdir -p "$HOME/.config/trace"
if [ ! -f "$HOME/.config/trace/config.toml" ]; then
  cat > "$HOME/.config/trace/config.toml" <<EOF
[start]
  port           = 4000
  upstream       = "$UPSTREAM"
  retention_days = 30
  # redact_fields = ["messages"]  # owner decision: redaction makes traces
                                  # useless for debugging, keep unredacted
                                  # only while the DB stays on loopback

[serve]
  port = 8080
EOF
  echo "config written: $HOME/.config/trace/config.toml"
else
  echo "config exists, leaving it: $HOME/.config/trace/config.toml"
fi
cat "$HOME/.config/trace/config.toml"

echo "=== 6. Start services ==="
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
ExecStart=$HOME/.local/bin/trace start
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
ExecStart=$HOME/.local/bin/trace serve
Restart=always
RestartSec=5

[Install]
WantedBy=default.target
EOF
  systemctl --user daemon-reload
  systemctl --user enable --now opentrace.service opentrace-ui.service
  systemctl --user status opentrace.service --no-pager | head -8
elif [ "$(uname)" = "Darwin" ]; then
  echo "platform: macOS (launchctl)"
  launchctl bootout gui/$(id -u)/ai.t27.opentrace 2>/dev/null || true
  launchctl bootout gui/$(id -u)/ai.t27.opentrace-ui 2>/dev/null || true
  launchctl bootstrap gui/$(id -u) "$HOME/Library/LaunchAgents/ai.t27.opentrace.plist" 2>/dev/null \
    || echo "note: ai.t27.opentrace.plist not installed; start manually: trace start & trace serve &"
else
  echo "platform: unknown; start manually: trace start & trace serve &"
fi

echo "=== 7. Health ==="
sleep 2
curl -s -m 3 -o /dev/null -w "proxy :4000 -> %{http_code}\n" "http://127.0.0.1:4000/v1/models" || true
curl -s -m 3 -o /dev/null -w "dashboard :8080 -> %{http_code}\n" "http://127.0.0.1:8080/" || true
echo "=== DONE: dashboard http://localhost:8080/ ==="
