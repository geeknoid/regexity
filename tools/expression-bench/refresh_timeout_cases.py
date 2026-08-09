#!/usr/bin/env python3
"""Regenerate `timeout_cases.txt` from a completed ten-second-budget rerun.

B7 asks for one checked-in, exact set of the corpus expressions that still
time out at a ten-second per-case budget, so that P14, T2 and the corpus gate
refer to the same witnesses rather than narrative counts that drift
independently. This script is the one place that set is derived, from
`results/runtime-timeout-rerun.ndjson` -- the ndjson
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
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
CORPUS = ROOT / "expressions.json"
RERUN = HERE / "results" / "runtime-timeout-rerun.ndjson"
ORIGINAL = HERE / "results" / "runtime.ndjson"
COMPILE = HERE / "results" / "compile.ndjson"
RERUN_COMPILE = HERE / "results" / "runtime-timeout-rerun-compile.ndjson"
OUTPUT = HERE / "timeout_cases.txt"


def load_records(path: Path) -> list[dict]:
    return [json.loads(line) for line in path.read_text().splitlines() if line]


def count_backend(plan: str | None) -> str:
    match = re.search(r"backend: ([^,}]+(?:\([^)]*\))?)", plan or "")
    return match.group(1) if match else "unknown"


def timeout_details(
    rows: list[dict], compile_rows: list[dict], plan_rows: list[dict]
) -> dict[int, dict]:
    compile_by_index = {row["index"]: row for row in compile_rows}
    plan_by_index = {row["index"]: row for row in plan_rows}
    current_regime: dict[int, str] = {}
    completed: dict[tuple[int, str], list[str]] = {}
    details = {}
    for row in rows:
        index = row.get("index")
        if row["kind"] == "regime_start":
            current_regime[index] = row["regime"]
            completed[index, row["regime"]] = []
        elif row["kind"] == "runtime":
            completed.setdefault((index, row["regime"]), []).append(
                row["implementation"]
            )
        elif row["kind"] == "timeout":
            regime = current_regime.get(index)
            finished = completed.get((index, regime), [])
            metadata = plan_by_index.get(index, compile_by_index[index])
            expected = []
            if metadata["native_status"] == "accepted":
                expected.append("regexity-native")
            if metadata.get("rust_regexity_status") == "accepted":
                expected.extend(("regexity-rust", "rust-regex"))
            implementation = next(
                (name for name in expected if name not in finished), "unknown"
            )
            plan = (
                metadata.get("rust_count_plan")
                if implementation == "regexity-rust"
                else metadata.get("count_plan")
            )
            details[index] = {
                "regime": regime,
                "implementation": implementation,
                "strategy": metadata["strategy"],
                "count_backend": count_backend(plan),
            }
    return details


def main() -> int:
    missing = [path for path in (RERUN, ORIGINAL, COMPILE) if not path.exists()]
    if missing:
        print(
            f"{', '.join(map(str, missing))} does not exist; run a complete "
            "two-second sweep and a ten-second-budget rerun over the "
            "suspects `results/runtime.ndjson` already flagged before "
            "regenerating the fixture (see this script's own module doc).",
            file=sys.stderr,
        )
        return 1

    rows = load_records(RERUN)
    original_rows = load_records(ORIGINAL)
    compile_rows = load_records(COMPILE)
    suspects = {
        row["index"] for row in original_rows if row.get("kind") == "timeout"
    }
    terminal = [
        row["index"]
        for row in rows
        if row.get("kind") in {"timeout", "case_end", "case_failure"}
    ]
    duplicate_terminal = sorted(
        index for index in set(terminal) if terminal.count(index) != 1
    )
    missing_terminal = sorted(suspects - set(terminal))
    unexpected = sorted(set(terminal) - suspects)
    if duplicate_terminal or missing_terminal or unexpected:
        print(
            f"{RERUN} is not a complete one-result-per-suspect rerun: "
            f"{len(missing_terminal)} missing, {len(unexpected)} unexpected, "
            f"{len(duplicate_terminal)} duplicated terminal outcomes.",
            file=sys.stderr,
        )
        if missing_terminal:
            print(f"missing indexes: {missing_terminal}", file=sys.stderr)
        if unexpected:
            print(f"unexpected indexes: {unexpected}", file=sys.stderr)
        if duplicate_terminal:
            print(f"duplicated indexes: {duplicate_terminal}", file=sys.stderr)
        return 1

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
    plan_rows = load_records(RERUN_COMPILE) if RERUN_COMPILE.exists() else compile_rows
    timeout_indices = sorted({row["index"] for row in timeouts})
    details = timeout_details(rows, compile_rows, plan_rows)
    unknown = [
        index
        for index in timeout_indices
        if details[index]["implementation"] == "unknown"
    ]
    if unknown:
        print(
            f"{RERUN} has timeouts whose implementation cannot be attributed: "
            f"{unknown}",
            file=sys.stderr,
        )
        return 1
    indices = [
        index
        for index in timeout_indices
        if details[index]["implementation"].startswith("regexity-")
    ]
    missing_plans = sorted(set(indices) - {row["index"] for row in plan_rows})
    if missing_plans:
        print(
            f"{RERUN_COMPILE} does not describe every persistent witness: "
            f"{missing_plans}",
            file=sys.stderr,
        )
        return 1
    witness_records = []
    for index in indices:
        record = corpus[index]
        witness_records.append(
            {
                "index": index,
                "timeout_ms": budget,
                **details[index],
                "engine": record.get("engine"),
                "expression": record.get("expression"),
                "url": record.get("url"),
            }
        )

    header = (
        "# JSON Lines. One record per persistent Regexity runtime timeout at the\n"
        f"# {budget}ms budget this file was regenerated from. Regenerate with\n"
        "# `tools/expression-bench/refresh_timeout_cases.py` (see its module doc for\n"
        f"# the complete rerun of all {len(suspects)} two-second suspects that must\n"
        "# exist first); do not hand-edit. `strategy`, `count_backend`, `regime`,\n"
        "# and `implementation` retain the independent timeout-cause cluster.\n"
        "# Consumed by B7's corpus gate, P16 and T2 as the one authoritative set -- see\n"
        "# `crates/regexity/docs/TODO.md`.\n"
    )
    with OUTPUT.open("w", encoding="utf-8") as out:
        out.write(header)
        for record in witness_records:
            out.write(json.dumps(record, ensure_ascii=False, sort_keys=True) + "\n")

    print(f"wrote {len(witness_records)} cases to {OUTPUT}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
