#!/usr/bin/env bash
# scripts/up.sh —	idempotentный запуск всех сервисов T27OS Ladder.
# Слушает только на 127.0.0.1. Ключи читаются из $VAULT_ENV (по умолчанию
# ~/.t27-vault/llm.env), никогда не выводятся в логи.
#
# Использование: bash scripts/up.sh [VAULT_ENV_PATH]
#
# Требуется owner GO перед запуском (AUTONOMY.md §9).

set -euo pipefail

VAULT_ENV="${1:-${HOME}/.t27-vault/llm.env}"
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

OPENTRACE_PORT=4000
HEAD_PORT=3133
WATCHDOG_PORT=3135
LADDER_PORT=3131

log() { printf '[up] %s\n' "$*"; }
err() { printf '[up][ERROR] %s\n' "$*" >&2; }

# --- 1. Проверим наличие vault-файла с ключами ---
if [[ ! -f "$VAULT_ENV" ]]; then
  err "Vault файл не найден: $VAULT_ENV"
  err "Положите ключи в $VAULT_ENV (права 0600) и повторите."
  exit 1
fi

# Проверяем права (не 600 — предупреждение, но не ошибка)
VAULT_PERMS="$(stat -f '%Lp' "$VAULT_ENV" 2>/dev/null || stat -c '%a' "$VAULT_ENV" 2>/dev/null || echo unknown)"
if [[ "$VAULT_PERMS" != "600" ]]; then
  err "ВНИМАНИЕ: права на $VAULT_ENV = $VAULT_PERMS, ожидается 600."
  err "Выполните: chmod 600 $VAULT_ENV"
fi

# --- 2. Проверим наличие OpenTrace ---
OPENTRACE_CANDIDATES=(
  "$REPO_ROOT/servers/opentrace"
  "$REPO_ROOT/servers/opentrace.py"
  "$REPO_ROOT/servers/opentrace.js"
  "$REPO_ROOT/components/ladder/*/opentrace"
)
OPENTRACE_FOUND=0
for cand in "${OPENTRACE_CANDIDATES[@]}"; do
  # shellcheck disable=SC2086
  if [[ -f $cand ]] || compgen -G "$cand" > /dev/null 2>&1; then
    OPENTRACE_FOUND=1
    OPENTRACE_BIN="$cand"
    break
  fi
done

if [[ $OPENTRACE_FOUND -eq 0 ]]; then
  # OpenTrace может быть запущен отдельно (не в репозитории) — проверяем порт
  if curl -s -f "http://127.0.0.1:$OPENTRACE_PORT/" >/dev/null 2>&1; then
    log "OpenTrace уже запущен на 127.0.0.1:$OPENTRACE_PORT (не из репозитория)"
  else
    err "ОШИБКА: реализация OpenTrace сервера не найдена."
    err "Найдите OpenTrace-сервер и поместите в servers/opentrace,"
    err "или запустите отдельно на 127.0.0.1:$OPENTRACE_PORT перед этим скриптом."
    exit 1
  fi
else
  log "Найден OpenTrace: $OPENTRACE_BIN"
fi

# --- 3. Проверим, что порты свободны ---
check_port_free() {
  local port="$1"
  if command -v lsof >/dev/null 2>&1; then
    if lsof -nP -iTCP:"$port" -sTCP:LISTEN >/dev/null 2>&1; then
      err "Порт $port уже занят. Освободите его и повторите."
      return 1
    fi
  else
    log "lsof недоступен, пропускаем проверку порта $port (проверьте вручную)."
  fi
  return 0
}

check_port_free "$HEAD_PORT" || exit 1
check_port_free "$WATCHDOG_PORT" || exit 1
check_port_free "$LADDER_PORT" || exit 1

# --- 4. Запуск ladder head (Python) ---
log "Запуск ladder head на 127.0.0.1:$HEAD_PORT ..."
# Устанавливаем переменные окружения из vault-файла (не печатаем значения).
set -a
. "$VAULT_ENV"
set +a
export REALLM_HEAD_PORT="$HEAD_PORT"
export REALLM_FALLBACK_PORT="$LADDER_PORT"
export TRACE_DB_PATH="${HOME}/.trace/trace.db"
export TRACE_ENDPOINT="http://127.0.0.1:$OPENTRACE_PORT/v1"

mkdir -p "${HOME}/.trace" "${HOME}/.t27os/heartbeats" "${HOME}/.t27os/checkpoints"

python3 "$REPO_ROOT/servers/ladder_reallm_head.py" &
HEAD_PID=$!
echo "$HEAD_PID" > "$REPO_ROOT/.t27os-run/head.pid"
log "Head PID=$HEAD_PID"

# --- 5. Запуск watchdog ---
log "Запуск watchdog на 127.0.0.1:$WATCHDOG_PORT ..."
export WATCHDOG_HEARTBEAT_DIR="${HOME}/.t27os/heartbeats"
export WATCHDOG_CHECKPOINT_DIR="${HOME}/.t27os/checkpoints"
export WATCHDOG_PORT="$WATCHDOG_PORT"

python3 "$REPO_ROOT/servers/ladder_watchdog.py" &
WATCHDOG_PID=$!
echo "$WATCHDOG_PID" > "$REPO_ROOT/.t27os-run/watchdog.pid"
log "Watchdog PID=$WATCHDOG_PID"

log "Все сервисы запущены. Ожидание готовности..."
sleep 3

# --- 6. Быстрая проверка ---
bash "$REPO_ROOT/scripts/health-check.sh" "$VAULT_ENV"
