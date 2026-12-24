#!/usr/bin/env bash
# scripts/test-pareto.sh — regression tests for pareto-analysis.py time-ordering.
# Asserts the tool never misstates: legacy vs timed, counts, and the no-legacy case.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
P="$HERE/scripts/pareto-analysis.py"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
fail=0

check() { # check <name> <file> <expected-substring>
  local name="$1" file="$2" want="$3" got
  got="$(python3 "$P" "$file" 2>&1)"
  if grep -qF "$want" <<<"$got"; then
    echo "PASS: $name"
  else
    echo "FAIL: $name — missing: $want"; echo "--- output ---"; echo "$got" | head -30; fail=1
  fi
}

# A: legacy only -> all failures untimed, no timed runs
cat > "$TMP/legacy.log" <<'EOF'
==> Проверка /health
  FAIL: OpenTrace (http://127.0.0.1:4000/) -> HTTP 000000000
  FAIL: Ladder native (http://127.0.0.1:3131/health) -> HTTP 000000000
EOF
check "legacy-only reports untimed" "$TMP/legacy.log" "legacy untimed failures: 2"
check "legacy-only has no timestamped failures" "$TMP/legacy.log" "runs with timestamped failures: 0"

# B: mixed legacy + one timed failing run
cat > "$TMP/mixed.log" <<'EOF'
  FAIL: OpenTrace (http://127.0.0.1:4000/) -> HTTP 000000000
### run 2026-12-24T09:00:00Z rc=1
  FAIL: OpenTrace (http://127.0.0.1:4000/) -> HTTP 000000000
### end 2026-12-24T09:00:00Z
EOF
check "mixed counts legacy separately" "$TMP/mixed.log" "legacy untimed failures: 1"
check "mixed places the timed failure" "$TMP/mixed.log" "1  2026-12-24T09:00:00Z"

# C: timed-only, no legacy -> must NOT print the legacy note
cat > "$TMP/timed.log" <<'EOF'
### run 2026-12-24T10:00:00Z rc=0
  PASS: OpenTrace -> HTTP 200
### end 2026-12-24T10:00:00Z
### run 2026-12-24T11:00:00Z rc=1
  FAIL: Watchdog (http://127.0.0.1:3135/health) -> HTTP 000000000
### end 2026-12-24T11:00:00Z
EOF
check "timed-only has zero legacy" "$TMP/timed.log" "legacy untimed failures: 0"
if python3 "$P" "$TMP/timed.log" 2>&1 | grep -qF "legacy lines predate run banners"; then
  echo "FAIL: timed-only incorrectly printed the legacy note"; fail=1
else
  echo "PASS: timed-only does not print legacy note"
fi

# D: clean log (0 failures) must not invent a Pareto
cat > "$TMP/clean.log" <<'EOF'
==> Проверка /health
  PASS: OpenTrace -> HTTP 200
EOF
check "clean log reports 0 FAIL honestly" "$TMP/clean.log" "0 FAIL lines"

exit "$fail"