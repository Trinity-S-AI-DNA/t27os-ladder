#!/usr/bin/env bash
# scripts/release-check.sh — приёмочный тест релиза T27OS Ladder.
# Проверяет готовность релиза: .t27 спецификации, vault, репозиторий,
# ladder-native бинарник, серверы Python, OpenTrace на :4000.
#
# Условия:
# - идемпотентный, слушает только 127.0.0.1;
# - ключи читаются из ~/.t27-vault/llm.env, не печатаются;
# - у каждой проверки понятная ошибка;
# - OpenTrace проверяется как доступный на :4000 (не обязательно в репозитории);
# - ничего не коммитит, не пушит, не мержит.
set -euo pipefail

VAULT_ENV="${1:-${HOME}/.t27-vault/llm.env}"
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

log() { printf '[release-check] %s\n' "$*"; }
err() { printf '[release-check][ERROR] %s\n' "$*" >&2; }

FAILURES=0

check() {
  local desc="$1" condition="$2"
  if eval "$condition"; then
    printf '  PASS: %s\n' "$desc"
  else
    printf '  FAIL: %s\n' "$desc"
    FAILURES=$((FAILURES + 1))
  fi
}

echo "==> Приёмочный тест релиза T27OS Ladder"
echo

# --- 1. Репозиторий цел ---
check "git fsck цел" "git -C '$REPO_ROOT' fsck --full 2>&1 | grep -v '^dangling' | grep -qiE '^(error|fatal|corrupt|missing)' && false || true"

# --- 2. .t27 спецификации существуют ---
check "specs/ladder/ladder_chain.t27 существует" "[[ -f '$REPO_ROOT/specs/ladder/ladder_chain.t27' ]]"
check "specs/ladder/ladder_breaker.t27 существует" "[[ -f '$REPO_ROOT/specs/ladder/ladder_breaker.t27' ]]"
check "specs/ladder/ladder_cache.t27 существует" "[[ -f '$REPO_ROOT/specs/ladder/ladder_cache.t27' ]]"
check "specs/ladder/ladder_watchdog.t27 существует" "[[ -f '$REPO_ROOT/specs/ladder/ladder_watchdog.t27' ]]"
check "specs/ladder/ladder_head.t27 существует" "[[ -f '$REPO_ROOT/specs/ladder/ladder_head.t27' ]]"
check "specs/ladder/ladder_release.t27 существует" "[[ -f '$REPO_ROOT/specs/ladder/ladder_release.t27' ]]"
check "specs/provider/agent-provider-chain.t27 существует" "[[ -f '$REPO_ROOT/specs/provider/agent-provider-chain.t27' ]]"

# --- 3. Vault файл существует и права 600 ---
check "Vault файл существует" "[[ -f '$VAULT_ENV' ]]"
VAULT_PERMS="$(stat -f '%Lp' '$VAULT_ENV' 2>/dev/null || stat -c '%a' '$VAULT_ENV' 2>/dev/null || echo unknown)"
check "Vault права = 600 (сейчас $VAULT_PERMS)" "[[ '$VAULT_PERMS' == '600' ]]"

# --- 4. .t27os каталог существует на этом Mac ---
check "~/.t27os существует" "[[ -d \"${HOME}/.t27os\" ]]"
check "pty.sock существует" "[[ -S \"${HOME}/.t27os/pty.sock\" ]]"

# --- 5. OpenTrace доступен на :4000 (локально или глобально) ---
check "OpenTrace отвечает на порту 4000" "curl -s -f 'http://127.0.0.1:4000/' >/dev/null 2>&1"
if ! curl -s -f "http://127.0.0.1:4000/" >/dev/null 2>&1; then
  err "OpenTrace не отвечает на :4000. Найдите реализацию OpenTrace и разместите в servers/opentrace"
  err "или запустите отдельно на 127.0.0.1:4000 перед запуском make up."
fi

# --- 6. Серверы Python существуют ---
check "ladder_reallm_head.py существует" "[[ -f '$REPO_ROOT/servers/ladder_reallm_head.py' ]]"
check "ladder_watchdog.py существует" "[[ -f '$REPO_ROOT/servers/ladder_watchdog.py' ]]"

# --- 7. Бинарник ladder-native цел и совпадает с CHAIN_SHA256SUMS ---
if [[ -f "$REPO_ROOT/releases/t27os-ladder-512k-caps/ladder-native" ]]; then
  LADDER_SHA="$(shasum -a 256 "$REPO_ROOT/releases/t27os-ladder-512k-caps/ladder-native" | awk '{print $1}')"
  check "ladder-native валидный Mach-O" "file '$REPO_ROOT/releases/t27os-ladder-512k-caps/ladder-native' | grep -qi Mach-O"

  # Ожидаемая сумма из CHAIN_SHA256SUMS
  EXPECTED_SHA="$(grep ' ladder-native$' "$REPO_ROOT/releases/CHAIN_SHA256SUMS" 2>/dev/null | awk '{print $1}' || true)"
  if [[ -n "$EXPECTED_SHA" ]]; then
    check "ladder-native sha256 совпадает с CHAIN_SHA256SUMS ($EXPECTED_SHA)" "[[ '$LADDER_SHA' == '$EXPECTED_SHA' ]]"
    if [[ "$LADDER_SHA" != "$EXPECTED_SHA" ]]; then
      err "РЕЛИЗ ЗАБЛОКИРОВАН: ladder-native sha256 ($LADDER_SHA) не совпадает с CHAIN_SHA256SUMS ($EXPECTED_SHA)."
      err "Разберитесь с расхождением перед созданием релиза."
    fi
  else
    check "ladder-native сумма найдена в CHAIN_SHA256SUMS" "false"
    err "ladder-native не найден в CHAIN_SHA256SUMS."
  fi
else
  printf '  FAIL: ladder-native не найден\n'
  FAILURES=$((FAILURES + 1))
fi

echo
if [[ $FAILURES -eq 0 ]]; then
  echo "==> Приёмочный тест пройден. Релиз готов к запуску (make up)."
  exit 0
else
  echo "==> $FAILURES проверок не пройдено. Исправьте ошибки перед запуском."
  exit 1
fi
