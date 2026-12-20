#!/usr/bin/env bash
# scripts/health-check.sh — проверка /health у каждого сервиса T27OS Ladder.
set -euo pipefail

VAULT_ENV="${1:-${HOME}/.t27-vault/llm.env}"
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

OPENTRACE_PORT=4000
HEAD_PORT=3133
WATCHDOG_PORT=3135
LADDER_PORT=3131

log() { printf '[health-check] %s\n' "$*"; }
err() { printf '[health-check][ERROR] %s\n' "$*" >&2; }

FAILURES=0

check_health() {
  local name="$1" url="$2"
  local code
  code="$(curl -s -o /dev/null -w '%{http_code}' --max-time 5 --connect-timeout 2 "$url" 2>/dev/null || echo '000000')"
  if [[ "$code" == "200" ]]; then
    printf '  PASS: %s (%s) -> HTTP %s\n' "$name" "$url" "$code"
  else
    printf '  FAIL: %s (%s) -> HTTP %s (expected 200)\n' "$name" "$url" "$code"
    FAILURES=$((FAILURES + 1))
  fi
}

echo "==> Проверка /health сервисов T27OS Ladder"
echo

check_health "OpenTrace"   "http://127.0.0.1:$OPENTRACE_PORT/"
check_health "Ladder head" "http://127.0.0.1:$HEAD_PORT/health"
check_health "Watchdog"    "http://127.0.0.1:$WATCHDOG_PORT/health"
check_health "Ladder native" "http://127.0.0.1:$LADDER_PORT/health"

echo
if [[ $FAILURES -eq 0 ]]; then
  echo "==> Все сервисы здоровы."
  exit 0
else
  echo "==> $FAILURES проверок не прошли. Релиз не готов."
  exit 1
fi
