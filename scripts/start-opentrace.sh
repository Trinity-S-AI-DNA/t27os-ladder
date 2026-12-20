#!/usr/bin/env bash
# scripts/start-opentrace.sh — Quick start OpenTrace
#
# OpenTrace is NOT an npm package. 'npm install -g opentrace' returns 404.
# The OpenTrace server binary must be found and placed in servers/opentrace
# (or started separately on 127.0.0.1:4000) before this script can run.
#
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OPENTRACE_PORT=4000

# Check if OpenTrace is already running
if curl -s -f "http://127.0.0.1:$OPENTRACE_PORT/" >/dev/null 2>&1; then
    echo "✓ OpenTrace is already running on port $OPENTRACE_PORT"
    exit 0
fi

echo "🔍 Checking for OpenTrace installation..."

# Try different ways to run OpenTrace
if command -v opentrace >/dev/null 2>&1; then
    echo "✓ Found OpenTrace globally"
    OPENTRACE_CMD="opentrace"
elif [[ -f "./node_modules/.bin/opentrace" ]]; then
    echo "✓ Found OpenTrace locally"
    OPENTRACE_CMD="./node_modules/.bin/opentrace"
elif [[ -f "$REPO_ROOT/servers/opentrace" ]]; then
    echo "✓ Found OpenTrace in repository"
    OPENTRACE_CMD="$REPO_ROOT/servers/opentrace"
else
    echo "❌ OpenTrace not found!"
    echo "OpenTrace is NOT an npm package — 'npm install -g opentrace' returns 404."
    echo "Please find OpenTrace implementation:"
    echo "  1. Check T27OS.app for the OpenTrace server binary"
    echo "  2. Look in ~/t27 or other repositories"
    echo "  3. Place it in servers/opentrace in this repository"
    echo "Then re-run: make setup-opentrace"
    exit 1
fi

echo "🚀 Starting OpenTrace..."

# Create necessary directories
mkdir -p "${HOME}/.trace"

# Start OpenTrace
"$OPENTRACE_CMD" --host 127.0.0.1 --port "$OPENTRACE_PORT" --db "${HOME}/.trace/trace.db" &
OPENTRACE_PID=$!

if [[ "$OPENTRACE_CMD" == "opentrace" ]]; then
    echo "✓ Started OpenTrace (global installation) with PID $OPENTRACE_PID"
else
    echo "✓ Started OpenTrace with PID $OPENTRACE_PID"
fi

# Wait for OpenTrace to start
for i in {1..15}; do
    if curl -s -f "http://127.0.0.1:$OPENTRACE_PORT/" >/dev/null 2>&1; then
        echo "✅ OpenTrace is ready!"
        echo "📊 API:  http://127.0.0.1:$OPENTRACE_PORT/"
        echo "🖥️  UI:   http://localhost:8080/"
        exit 0
    fi
    echo "Waiting... ($i/15)"
    sleep 1
done

echo "❌ ERROR: Failed to start OpenTrace"
kill $OPENTRACE_PID 2>/dev/null || true
exit 1
