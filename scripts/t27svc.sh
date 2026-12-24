#!/usr/bin/env bash
# t27svc — T27OS Ladder service status/restart.
# Deliberately SEPARATE from `tri` (which is the read-only IGLA-HSLM monitor).
# Usage: t27svc status <head|watchdog|opentrace> | t27svc restart <head|watchdog|opentrace>
set -euo pipefail

HEAD_URL="http://127.0.0.1:3133/health"
WATCHDOG_URL="http://127.0.0.1:3135/health"
OPENTRACE_URL="http://127.0.0.1:4000/"

HEAD_PID_PATTERN="ladder_reallm_head.py"
WATCHDOG_PID_PATTERN="ladder_watchdog.py"
OPENTRACE_PID_PATTERN="opentrace/trace --host 127.0.0.1 --port 4000"

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

status_one() {
  local name="$1" url="$2"
  local code
  code="$(curl -s -o /dev/null -w '%{http_code}' --max-time 5 --connect-timeout 2 "$url" 2>/dev/null || echo '000')"
  if [[ "$code" == "200" ]]; then
    printf 'PASS: %s (%s) -> HTTP 200\n' "$name" "$url"
    return 0
  fi
  printf 'FAIL: %s (%s) -> HTTP %s\n' "$name" "$url" "$code"
  return 1
}

# Simpler, explicit per-service restart to avoid ambiguous arg passing.
restart_head() {
  echo "-- restarting ladder head"
  pkill -f "$HEAD_PID_PATTERN" 2>/dev/null || true
  sleep 1
  ( cd "$REPO_ROOT" && nohup python3 servers/ladder_reallm_head.py >/tmp/t27svc-head.log 2>&1 & )
  local i
  for i in $(seq 1 15); do
    if curl -s -o /dev/null -f --max-time 2 "$HEAD_URL" 2>/dev/null; then
      echo "PASS: head up after ~$i s"
      return 0
    fi
    sleep 1
  done
  echo "FAIL: head did not come up (see /tmp/t27svc-head.log)"
  return 1
}

restart_watchdog() {
  echo "-- restarting watchdog"
  pkill -f "$WATCHDOG_PID_PATTERN" 2>/dev/null || true
  sleep 1
  ( cd "$REPO_ROOT" && nohup python3 servers/ladder_watchdog.py >/tmp/t27svc-watchdog.log 2>&1 & )
  local i
  for i in $(seq 1 15); do
    if curl -s -o /dev/null -f --max-time 2 "$WATCHDOG_URL" 2>/dev/null; then
      echo "PASS: watchdog up after ~$i s"
      return 0
    fi
    sleep 1
  done
  echo "FAIL: watchdog did not come up (see /tmp/t27svc-watchdog.log)"
  return 1
}

restart_opentrace() {
  echo "-- restarting opentrace"
  pkill -f "$OPENTRACE_PID_PATTERN" 2>/dev/null || true
  sleep 1
  ( cd "$REPO_ROOT" && nohup servers/opentrace/trace --host 127.0.0.1 --port 4000 --db "${HOME}/.trace/trace.db" >/tmp/t27svc-opentrace.log 2>&1 & )
  local i
  for i in $(seq 1 15); do
    if curl -s -o /dev/null -f --max-time 2 "$OPENTRACE_URL" 2>/dev/null; then
      echo "PASS: opentrace up after ~$i s"
      return 0
    fi
    sleep 1
  done
  echo "FAIL: opentrace did not come up (see /tmp/t27svc-opentrace.log)"
  return 1
}

cmd="${1:-}"; target="${2:-}"
case "$cmd" in
  status)
    rc=0
    status_one "OpenTrace" "$OPENTRACE_URL" || rc=1
    status_one "Ladder head" "$HEAD_URL" || rc=1
    status_one "Watchdog" "$WATCHDOG_URL" || rc=1
    exit "$rc"
    ;;
  restart)
    case "$target" in
      head) restart_head ;;
      watchdog) restart_watchdog ;;
      opentrace) restart_opentrace ;;
      *) echo "usage: t27svc restart <head|watchdog|opentrace>"; exit 2 ;;
    esac
    ;;
  *)
    echo "usage: t27svc status | t27svc restart <head|watchdog|opentrace>"
    exit 2
    ;;
esac