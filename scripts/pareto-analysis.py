#!/usr/bin/env python3
"""Compute a real Pareto analysis from health-check log lines.

Reads the log, groups FAIL lines by (service, symptom), counts occurrences,
and writes a data-backed report. It does not invent iteration counts or
"0 failures" claims: every number comes from the log file passed in.

Usage: pareto-analysis.py [logfile]
"""
import re
import sys
from collections import Counter
from datetime import datetime, timezone
from pathlib import Path

LOG = Path(sys.argv[1] if len(sys.argv) > 1 else ".t27os-run/health-cron.log")
OUT = Path(".t27os-run/pareto-last-analysis.txt")

FAIL_RE = re.compile(r"FAIL:\s+(?P<svc>[^:(]+)\s*(?:\((?P<detail>[^)]*)\))?")


def classify(svc: str, detail: str) -> str:
    d = (detail or "").lower()
    if "ladder native" in svc.lower() and "3131" in d:
        return "false-positive: HTTP probe of CLI binary on non-service port"
    if "no sha256 baseline" in d or "integrity" in d:
        return "config: missing/mismatched sha256 baseline for ladder-native"
    if "opentrace" in svc.lower():
        return "infra: OpenTrace endpoint unavailable"
    if "not found" in d:
        return "missing artifact: binary not found"
    return f"other: {svc.strip()} ({detail or 'no detail'})"


def main() -> int:
    if not LOG.exists():
        print(f"pareto: log not found: {LOG}", file=sys.stderr)
        return 2

    lines = LOG.read_text(errors="replace").splitlines()

    # Track the current run timestamp from "### run <ISO> rc=N" banners so failures
    # can be placed in time. Lines before the first banner are "legacy" (untimed).
    RUN_RE = re.compile(r"^### run (\S+) rc=(\d+)")
    fails = []  # (svc, detail, line, run_ts_or_None)
    current_ts = None
    run_count = 0
    for ln in lines:
        rm = RUN_RE.match(ln)
        if rm:
            current_ts = rm.group(1)
            run_count += 1
            continue
        m = FAIL_RE.search(ln)
        if m:
            fails.append((m.group("svc").strip(), m.group("detail") or "", ln, current_ts))

    total_fails = len(fails)
    now = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")

    groups = Counter()
    examples = {}
    for svc, detail, _ln, _ts in fails:
        cat = classify(svc, detail)
        groups[cat] += 1
        examples.setdefault(cat, detail)

    # Runs = timestamped banners, or legacy "Проверка /health" banners for old logs.
    if run_count:
        runs = run_count
    else:
        runs = sum(1 for ln in lines if "Проверка /health" in ln or "==> Проверка" in ln)

    # Time-ordered view: failures per run timestamp (legacy = None bucket).
    by_run = Counter()
    for _svc, _detail, _ln, ts in fails:
        by_run[ts or "__legacy__"] += 1
    legacy_fails = by_run.get("__legacy__", 0)
    timed_failing_runs = sum(1 for ts in by_run if ts != "__legacy__")

    out = []
    out.append("# Pareto analysis — data-backed (generated, not hand-written)")
    out.append(f"# generated: {now}")
    out.append(f"# source: {LOG} ({len(lines)} lines, {runs} health-check runs, {total_fails} FAIL lines)")
    out.append("#")
    if total_fails == 0:
        out.append("RESULT: 0 FAIL lines in this log. Current live state is verified separately")
        out.append("        by running scripts/health-check.sh (exit code), not by this file.")
    else:
        out.append("## Failure categories (by count)")
        for cat, n in groups.most_common():
            pct = (100.0 * n / total_fails) if total_fails else 0.0
            out.append(f"{n:3d}  {pct:5.1f}%  {cat}")
            if examples.get(cat):
                out.append(f"      example: {examples[cat][:160]}")
        out.append("")
        out.append("## Pareto reading")
        if groups:
            top_cat, top_n = groups.most_common(1)[0]
            top_pct = 100.0 * top_n / total_fails
            out.append(f"- Largest single category: '{top_cat}' ({top_n}/{total_fails}, {top_pct:.1f}%)")
            if top_pct >= 80:
                out.append("- 80/20 holds for the top category: fixing it removes the majority of logged failures.")
            else:
                out.append("- No single category reaches 80%; fix the top 2-3 categories together.")
        out.append("")
        out.append("## Time-ordered (failures per run)")
        if timed_failing_runs or legacy_fails:
            out.append(f"- Timestamped runs in log: {run_count}; runs with timestamped failures: {timed_failing_runs}; legacy untimed failures: {legacy_fails}")
            out.append("- Failures by run (newest last):")
            for ts in sorted(by_run, reverse=True)[:10]:
                label = "legacy (no timestamp)" if ts == "__legacy__" else ts
                out.append(f"  {by_run[ts]:3d}  {label}")
            if timed_failing_runs and legacy_fails:
                out.append("- NOTE: legacy lines predate run banners and cannot be placed in time;")
                out.append("  new runs are timestamped, so this becomes fully temporal going forward.")
        else:
            out.append("- (no failures to place in time)")

    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(out) + "\n")
    print("\n".join(out))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())