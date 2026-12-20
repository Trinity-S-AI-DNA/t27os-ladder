#!/usr/bin/env bash
# scripts/down.sh — остановка всех сервисов T27OS Ladder.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RUN_DIR="$REPO_ROOT/.t27os-run"

log() { printf '[down] %s\n' "$*"; }

stop_pid() {
  local name="$1" pidfile="$RUN_DIR/$name.pid"
  if [[ -f "$pidfile" ]]; then
    local pid
    pid="$(cat "$pidfile" 2>/dev/null || true)"
    if [[ -n "${pid:-}" ]] && kill -0 "$pid" 2>/dev/null; then
      # Verify the process command matches expected service
      local cmd
      cmd="$(ps -p "$pid" -o command= 2>/dev/null || true)"
      if [[ "$cmd" == *"ladder_watchdog"* ]] || [[ "$cmd" == *"ladder_reallm_head"* ]]; then
        log "Останавливаю $name (PID=$pid) ..."
        kill "$pid" 2>/dev/null || true
        sleep 1
        if kill -0 "$pid" 2>/dev/null; then
          kill -9 "$pid" 2>/dev/null || true
        fi
      else
        log "Пропускаю PID=$pid - это не процесс сервиса T27OS (команда: $cmd)"
      fi
    fi
    rm -f "$pidfile"
  fi
}

stop_pid watchdog
stop_pid head

log "Все сервисы остановлены."
