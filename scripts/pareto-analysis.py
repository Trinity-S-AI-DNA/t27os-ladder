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
    fails = []
    for ln in lines:
        m = FAIL_RE.search(ln)
        if m:
            fails.append((m.group("svc").strip(), m.group("detail") or "", ln))

    total_fails = len(fails)
    now = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")

    groups = Counter()
    examples = {}
    for svc, detail, _ in fails:
        cat = classify(svc, detail)
        groups[cat] += 1
        examples.setdefault(cat, detail)

    # Health-check runs = number of "Проверка /health" banners (one per invocation)
    runs = sum(1 for ln in lines if "Проверка /health" in ln or "==> Проверка" in ln)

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
        out.append("- NOTE: the log has no timestamps, so this is a count-based Pareto,")
        out.append("  not a time-ordered one. Adding run timestamps to health-check.sh is the")
        out.append("  follow-up that makes it temporal.")

    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(out) + "\n")
    print("\n".join(out))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())