#!/usr/bin/env bash
# ladder-restart.sh — diagnose and restart the ladder chain on Mac when stuck.
# Safe: runs diagnostics first, only restarts if service is not responding.
# Usage: bash ladder-restart.sh [--force]
set -euo pipefail

FORCE="${1:-}"
ISSUES=()

echo "=== 1. Ladder diagnostics ==="
echo "--- ports ---"
lsof -nP -iTCP -sTCP:LISTEN 2>/dev/null | grep -E '3131|3133|3134' || ISSUES+=("ports-not-listening")

echo "--- head :3133 /health ---"
HEAD_HEALTH=$(curl -s -m 3 http://127.0.0.1:3133/health 2>/dev/null || echo "")
if [ -z "$HEAD_HEALTH" ]; then
  ISSUES+=("head-not-responding")
  echo "HEAD: NOT RESPONDING"
else
  echo "$HEAD_HEALTH"
  IN_FLIGHT=$(echo "$HEAD_HEALTH" | python3 -c "import json,sys; print(json.load(sys.stdin).get('inFlight', 0))" 2>/dev/null || echo "unknown")
  CONCURRENCY=$(echo "$HEAD_HEALTH" | python3 -c "import json,sys; print(json.load(sys.stdin).get('concurrency', 16))" 2>/dev/null || echo "16")
  echo "inFlight=$IN_FLIGHT concurrency=$CONCURRENCY"
  if [ "$IN_FLIGHT" = "$CONCURRENCY" ] && [ "$FORCE" != "--force" ]; then
    ISSUES+=("in-flight-stuck")
    echo "WARNING: inFlight == concurrency with no visible load. Possibly stuck."
    echo "Use --force to restart anyway."
  fi
fi

echo "--- buffer :3134 /health ---"
BUF_HEALTH=$(curl -s -m 3 http://127.0.0.1:3134/health 2>/dev/null || echo "")
if [ -z "$BUF_HEALTH" ]; then
  ISSUES+=("buffer-not-responding")
  echo "BUFFER: NOT RESPONDING"
else
  echo "$BUF_HEALTH"
  QUEUE_DEPTH=$(echo "$BUF_HEALTH" | python3 -c "import json,sys; print(json.load(sys.stdin).get('queueDepth', 0))" 2>/dev/null || echo "?")
  echo "queueDepth=$QUEUE_DEPTH"
fi

echo "--- test request ---"
TEST_CODE=$(curl -s -m 10 -o /dev/null -w "%{http_code}" -X POST http://127.0.0.1:3133/v1/chat/completions \
  -H 'content-type: application/json' \
  -d '{"model":"auto","messages":[{"role":"user","content":"health-check"}],"max_tokens":1}' 2>/dev/null || echo "000")
echo "test request: HTTP $TEST_CODE"

echo "=== 2. Decision ==="
if [ ${#ISSUES[@]} -eq 0 ] && [ "$TEST_CODE" = "200" ]; then
  echo "All services healthy. No restart needed."
  exit 0
fi

if [ "$FORCE" != "--force" ]; then
  echo "Issues found: ${ISSUES[*]}"
  echo "Re-run with --force to restart, or fix the issue manually."
  exit 1
fi

echo "=== 3. Restarting ladder chain ==="

echo "--- stopping ladder-reallm ---"
launchctl bootout gui/$(id -u)/ai.t27.ladder-reallm 2>&1 || true
sleep 2

echo "--- starting ladder-reallm ---"
launchctl bootstrap gui/$(id -u) ~/Library/LaunchAgents/ai.t27.ladder-reallm.plist 2>&1 || true
sleep 4

echo "--- buffer ---"
launchctl bootout gui/$(id -u)/ai.t27.ladder-buffer 2>&1 || true
sleep 2
launchctl bootstrap gui/$(id -u) ~/Library/LaunchAgents/ai.t27.ladder-buffer.plist 2>&1 || true
sleep 3

echo "=== 4. Post-restart verification ==="
echo "--- ports ---"
lsof -nP -iTCP -sTCP:LISTEN 2>/dev/null | grep -E '3131|3133|3134' | awk '{print $1, $9}'

echo "--- health ---"
curl -s -m 3 http://127.0.0.1:3133/health

echo
echo "--- test request ---"
TEST_CODE=$(curl -s -m 15 -o /dev/null -w "%{http_code}" -X POST http://127.0.0.1:3133/v1/chat/completions \
  -H 'content-type: application/json' \
  -d '{"model":"auto","messages":[{"role":"user","content":"post-restart-check"}],"max_tokens":1}' 2>/dev/null || echo "000")
echo "test request: HTTP $TEST_CODE"

if [ "$TEST_CODE" = "200" ]; then
  echo "=== LADDER RESTARTED OK ==="
else
  echo "=== LADDER RESTART FAILED — check logs ==="
  tail -20 ~/.t27os/ladder-reallm.log
  exit 1
fi
