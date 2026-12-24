#!/usr/bin/env bash
# scripts/pareto-analysis.py -> bash wrapper kept for skill compat; real logic below in python.
# Usage: pareto-analysis.sh [logfile]
set -euo pipefail
LOG="${1:-$(dirname "$0")/../.t27os-run/health-cron.log}"
exec python3 "$(dirname "$0")/pareto-analysis.py" "$LOG"