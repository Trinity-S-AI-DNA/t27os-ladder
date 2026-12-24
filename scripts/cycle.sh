#!/usr/bin/env bash
# scripts/cycle.sh — hourly improvement cycle: health check + real pareto.
# Low frequency by design (hourly, not */5): the owner rejected 5-minute spam.
# Uses flock so a slow run never overlaps the next.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RUN="$REPO_ROOT/.t27os-run"
LOG="$RUN/cycle.log"
mkdir -p "$RUN"

LOCK="$RUN/.cycle.lock"
# Portable lock (macOS has no flock): mkdir is atomic. Reclaim only when the
# recorded pid is gone, so a crashed run cannot block the cycle forever.
# PID reuse is a theoretical risk accepted for a low-frequency hourly job.
if ! mkdir "$LOCK" 2>/dev/null; then
  oldpid="$(cat "$LOCK/pid" 2>/dev/null || true)"
  if [ -n "$oldpid" ] && ! kill -0 "$oldpid" 2>/dev/null; then
    echo "[$(date -u +%H:%M:%SZ)] cycle: reclaiming stale lock (pid $oldpid gone)" >> "$LOG"
    rm -rf "$LOCK"
    mkdir "$LOCK" 2>/dev/null || { echo "[$(date -u +%H:%M:%SZ)] cycle: lock busy, skipping" >> "$LOG"; exit 0; }
  else
    echo "[$(date -u +%H:%M:%SZ)] cycle: previous run still active, skipping" >> "$LOG"
    exit 0
  fi
fi
echo $$ > "$LOCK/pid"
trap 'rm -rf "$LOCK"' EXIT

echo "[$(date -u +%Y-%m-%dT%H:%M:%SZ)] === cycle start ===" >> "$LOG"

if bash "$REPO_ROOT/scripts/health-check.sh" "${HOME}/.t27-vault/llm.env" >> "$LOG" 2>&1; then
  echo "[$(date -u +%H:%M:%SZ)] health: PASS" >> "$LOG"
else
  echo "[$(date -u +%H:%M:%SZ)] health: FAIL (see above)" >> "$LOG"
fi

python3 "$REPO_ROOT/scripts/pareto-analysis.py" "$RUN/health-cron.log" >> "$LOG" 2>&1 || \
  echo "[$(date -u +%H:%M:%SZ)] pareto: error" >> "$LOG"

echo "[$(date -u +%H:%M:%SZ)] === cycle end ===" >> "$LOG"