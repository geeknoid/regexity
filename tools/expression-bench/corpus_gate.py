#!/usr/bin/env python3
"""B7: the corpus sweep's blocking timeout gate.

`run.py` records every case where Regexity's own runtime exceeds
`--case-timeout-ms` as a `{"kind": "timeout", ...}` line in its ndjson output.
This script turns that raw record into the actual B7 acceptance property: a
newly discovered timeout is a wall-clock loss that "automatically enters the
reduction queue" -- which this makes true by failing the nightly job loudly,
naming the new index, rather than only accumulating silently in a results
file nobody diffs.

`timeout_cases.txt` is the checked-in reference: the witnesses a complete
ten-second-budget confirmation found. A case in that fixture timing out again
is expected, not a regression. A case *not* in the fixture timing out is the
new loss this script exists to catch.

Usage (typically after `run.py` has produced `results/runtime.ndjson`,
directly or via a rerun such as `results/runtime-timeout-rerun.ndjson`):

    ./corpus_gate.py results/runtime.ndjson [results/runtime-timeout-rerun.ndjson ...]

Exits non-zero exactly when a timeout outside the known set is found. Also
reports (without failing) any known witness that did *not* time out in this
run, since that is progress worth surfacing: it means B5 reduced it, or a
size/regime difference made this particular run miss it, and either way the
fixture is now stale and `refresh_timeout_cases.py` should be re-run.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
FIXTURE = HERE / "timeout_cases.txt"


def load_fixture() -> dict[int, dict]:
    known = {}
    for line in FIXTURE.read_text().splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        record = json.loads(line)
        known[record["index"]] = record
    return known


def load_timeouts(paths: list[Path]) -> set[int]:
    found = set()
    for path in paths:
        current_regime = {}
        completed = {}
        for line in path.read_text().splitlines():
            if not line:
                continue
            record = json.loads(line)
            index = record.get("index")
            if record.get("kind") == "regime_start":
                current_regime[index] = record["regime"]
                completed[index, record["regime"]] = set()
            elif record.get("kind") == "runtime":
                completed.setdefault((index, record["regime"]), set()).add(
                    record["implementation"]
                )
            elif record.get("kind") == "timeout" and not {
                "regexity-native",
                "regexity-rust",
            }.issubset(completed.get((index, current_regime.get(index)), set())):
                found.add(record["index"])
    return found


def main(argv: list[str]) -> int:
    if not argv:
        print(
            "usage: corpus_gate.py RESULTS.ndjson [RESULTS.ndjson ...]",
            file=sys.stderr,
        )
        return 2

    known = load_fixture()
    observed = load_timeouts([Path(p) for p in argv])

    newly_discovered = sorted(observed - known.keys())
    recovered = sorted(known.keys() - observed)

    if recovered:
        print(
            f"{len(recovered)} of {len(known)} known timeout witnesses did not time "
            f"out in this run: {recovered}\n"
            "This is progress (B5 reduced them, or this run's regime/size differs) "
            "rather than a failure. Refresh the fixture with "
            "`./refresh_timeout_cases.py` once a rerun confirms they no longer "
            "belong in it.",
            file=sys.stderr,
        )

    if newly_discovered:
        print(
            f"{len(newly_discovered)} corpus expression(s) time out that are not in "
            f"{FIXTURE.name}: {newly_discovered}\n"
            "A newly discovered wall-clock loss must enter the reduction queue "
            "(B5/B7) rather than pass silently. Investigate these indices in "
            "expressions.json, then either fix the pathology or, if it is already "
            "tracked elsewhere, add it to the fixture with "
            "`./refresh_timeout_cases.py` after confirming it belongs there.",
            file=sys.stderr,
        )
        return 1

    print(
        f"no new timeouts: {len(observed)} observed, all within the "
        f"{len(known)}-case known set ({len(recovered)} recovered)."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
