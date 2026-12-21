#!/bin/sh
# Smoke test for the T27 Ladder + GODMODE kit.
# POSIX sh, no dependencies beyond curl. Prints one line per check and exits
# non-zero when a check fails.
#
#   ./verify.sh [port]      (default port 31311, never the production 3131)

set -u
KIT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
PORT=${1:-31311}
LADDER="$KIT_DIR/ladder/ladder-native"
PATCH="$KIT_DIR/dsh/t27-godmode.patch.yml"
HEALTH="$KIT_DIR/ladder-health.json"
LOG="$KIT_DIR/ladder-smoke.log"
fail=0

sha256_of() {
  if command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | cut -d' ' -f1
  else
    sha256sum "$1" | cut -d' ' -f1
  fi
}

echo "== 1. ladder binary"
if [ ! -x "$LADDER" ]; then
  echo "FAIL  $LADDER is missing or not executable"
  fail=1
else
  echo "ok    sha256 $(sha256_of "$LADDER")"
fi

echo "== 2. ladder on 127.0.0.1:$PORT"
rm -f "$HEALTH"
LADDER_PORT="$PORT" "$LADDER" > "$LOG" 2>&1 &
LPID=$!
trap 'kill "$LPID" 2>/dev/null' EXIT INT TERM
i=0
while [ "$i" -lt 40 ]; do
  if curl -fsS -m 5 "http://127.0.0.1:$PORT/health" > "$HEALTH" 2>/dev/null; then
    break
  fi
  i=$((i + 1))
  sleep 1
done
if [ -s "$HEALTH" ]; then
  echo "ok    /health answered"
  echo "      $(cat "$HEALTH")"
else
  echo "FAIL  /health did not answer within 40 s"
  tail -5 "$LOG" 2>/dev/null
  fail=1
fi
kill "$LPID" 2>/dev/null
wait "$LPID" 2>/dev/null
trap - EXIT INT TERM

echo "== 3. dsh profile overlay"
DSH_BIN=$(command -v dsh 2>/dev/null || true)
if [ -z "$DSH_BIN" ] && [ -x "$HOME/dsh/node_modules/.bin/dsh" ]; then
  DSH_BIN="$HOME/dsh/node_modules/.bin/dsh"
fi
if [ -z "$DSH_BIN" ]; then
  echo "skip  dsh is not on PATH (install the DSH kit first)"
else
  DUMP=$("$DSH_BIN" --profile web --patch "$PATCH" --dump-config 2>&1)
  if printf '%s\n' "$DUMP" | grep -q "baseURL: http://127.0.0.1:3131/v1"; then
    echo "ok    the overlay composes, the ladder route is present"
  else
    echo "FAIL  the overlay did not compose"
    printf '%s\n' "$DUMP" | tail -10
    fail=1
  fi
  if printf '%s\n' "$DUMP" | grep -q "provider: t27-ladder"; then
    echo "ok    the default model route is the ladder"
  else
    echo "FAIL  the default model route is not the ladder"
    fail=1
  fi
  if printf '%s\n' "$DUMP" | grep -q "defaultPreset: danger-full-access"; then
    echo "ok    default permission preset is danger-full-access"
  else
    echo "FAIL  default permission preset is not danger-full-access"
    fail=1
  fi
fi

echo "== 4. godmode instructions"
GODMODE="$HOME/.dsh/AGENTS.md"
if [ -f "$GODMODE" ] && grep -q "GODMODE" "$GODMODE"; then
  echo "ok    $GODMODE"
else
  echo "skip  $GODMODE not installed yet (see INSTALL.md step 4)"
fi

if [ "$fail" -eq 0 ]; then
  echo "RESULT: all executed checks passed"
  exit 0
fi
echo "RESULT: at least one check failed"
exit 1
