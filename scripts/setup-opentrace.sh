#!/usr/bin/env bash
# scripts/setup-opentrace.sh — Install and start OpenTrace server
#
# OpenTrace is NOT an npm package. This script only checks if OpenTrace
# is already running on :4000 or available in servers/opentrace.
# It does NOT download or install anything from the network.
#
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OPENTRACE_PORT=4000
OPENTRACE_PID_FILE="$REPO_ROOT/.t27os-run/opentrace.pid"

log() { printf '[opentrace-setup] %s\n' "$*"; }

# Check if already running
if curl -s -f "http://127.0.0.1:$OPENTRACE_PORT/" >/dev/null 2>&1; then
    log "OpenTrace already responding on port $OPENTRACE_PORT"
    exit 0
fi

# Check for binary in repository
if [[ -f "$REPO_ROOT/servers/opentrace" ]]; then
    log "Found OpenTrace in servers/opentrace"
    mkdir -p "$REPO_ROOT/.t27os-run"
    "$REPO_ROOT/servers/opentrace" --host 127.0.0.1 --port "$OPENTRACE_PORT" --db "${HOME}/.trace/trace.db" &
    OPENTRACE_PID=$!
    echo "$OPENTRACE_PID" > "$OPENTRACE_PID_FILE"
    log "OpenTrace PID=$OPENTRACE_PID"

    for i in {1..15}; do
        if curl -s -f "http://127.0.0.1:$OPENTRACE_PORT/" >/dev/null 2>&1; then
            log "OpenTrace is ready!"
            exit 0
        fi
        sleep 1
    done
    log "ERROR: OpenTrace failed to start"
    exit 1
fi

log "OpenTrace not found!"
log "Please find OpenTrace implementation:"
log "  1. Check T27OS.app for the OpenTrace server binary"
log "  2. Look in ~/t27 or other repositories"
log "  3. Place it in servers/opentrace in this repository"
log "Or start it separately on 127.0.0.1:$OPENTRACE_PORT"
exit 1
