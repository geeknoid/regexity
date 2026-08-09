#!/usr/bin/env python3
"""Regenerate `timeout_cases.txt` from a completed ten-second-budget rerun.

B7 asks for one checked-in, exact set of the corpus expressions that still
time out Regexity's own runtime at a ten-second per-case budget, so that P14,
T2 and the corpus gate all refer to the same 71 witnesses rather than three
narrative counts that drift independently. This script is the one place that
set is derived, from `results/runtime-timeout-rerun.ndjson` -- the ndjson
`run.py --case-timeout-ms 10000` writes when rerunning exactly the cases a
first, cheaper pass (`results/runtime.ndjson`, `--case-timeout-ms 2000`)
already flagged as slow. Re-running only the suspects at the full budget is
what keeps a ten-second-per-case sweep affordable over a 16,728-case corpus.

Usage, once a rerun exists:

    ./run.py --start <first-suspect> ... --case-timeout-ms 10000
    ./refresh_timeout_cases.py

The output is deliberately JSON Lines rather than a plain list of pattern
text: several corpus expressions contain literal newlines, tabs and embedded
comments (`(?x)` free-spacing mode), which a line-oriented format cannot carry
without escaping ambiguity. JSON Lines carries them exactly, one record per
line, and needs no bespoke parser on either side (`json.loads` in Python,
`serde_json::Deserializer::from_str(...).into_iter()` in Rust).
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
CORPUS = ROOT / "expressions.json"
RERUN = HERE / "results" / "runtime-timeout-rerun.ndjson"
OUTPUT = HERE / "timeout_cases.txt"


def main() -> int:
    if not RERUN.exists():
        print(
            f"{RERUN} does not exist; run a ten-second-budget rerun over the "
            "suspects `results/runtime.ndjson` already flagged before "
            "regenerating the fixture (see this script's own module doc).",
            file=sys.stderr,
        )
        return 1

    rows = [json.loads(line) for line in RERUN.read_text().splitlines() if line]
    timeouts = [row for row in rows if row["kind"] == "timeout"]
    if not timeouts:
        print(f"{RERUN} contains no timeout records; nothing to refresh.", file=sys.stderr)
        return 1

    budget_ms = {row["timeout_ms"] for row in timeouts}
    if len(budget_ms) != 1:
        print(
            f"{RERUN} mixes timeout budgets {sorted(budget_ms)}; a fixture must come "
            "from one exact, uniform rerun, not a merge of several.",
            file=sys.stderr,
        )
        return 1
    (budget,) = budget_ms

    corpus = json.loads(CORPUS.read_text())
    indices = sorted({row["index"] for row in timeouts})

    records = []
    for index in indices:
        record = corpus[index]
        records.append(
            {
                "index": index,
                "timeout_ms": budget,
                "engine": record.get("engine"),
                "expression": record.get("expression"),
                "url": record.get("url"),
            }
        )

    header = (
        "# JSON Lines. One record per persistent Regexity runtime timeout at the\n"
        f"# {budget}ms budget this file was regenerated from. Regenerate with\n"
        "# `tools/expression-bench/refresh_timeout_cases.py` (see its module doc for\n"
        "# the rerun that must exist first); do not hand-edit. Consumed by B7's\n"
        "# corpus gate, P14 and T2 as the one authoritative set of witnesses -- see\n"
        "# `crates/regexity/docs/TODO.md`.\n"
    )
    with OUTPUT.open("w", encoding="utf-8") as out:
        out.write(header)
        for record in records:
            out.write(json.dumps(record, ensure_ascii=False, sort_keys=True) + "\n")

    print(f"wrote {len(records)} cases to {OUTPUT}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
