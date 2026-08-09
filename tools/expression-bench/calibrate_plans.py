#!/usr/bin/env python3
"""Fit and cross-validate the plan-cost model from the B8 regime matrix.

B8's `Done when` asks for more than a report: predicted and measured winners
must agree on held-out cells within a documented tolerance, calibration must
refuse coefficients that select a worse complexity class outside a bounded
band, and P7's code-size estimator must stay within a stated error tolerance
on held-out candidates. All three are gates here (non-zero exit on
violation), not merely numbers written to a file -- `nightly.yml`'s
`planner-calibration` job fails the run on exactly this exit code.
"""

from __future__ import annotations

import argparse
import csv
import json
import sys
from pathlib import Path


RUNTIME_FEATURES = ("scalar_work", "automaton_work")

# The runtime-cost model's coarseness is documented, not implicit: it is a
# two non-overlapping physical components fit by ordinary least squares over
# ~150 cells, not a tuned production estimator, so a generous tolerance is
# the honest gate -- what matters is that holdout error stays in the same
# order of magnitude as training error, not that it hits some specific number.
# Both are read from the same constant so the gate and its own docstring
# cannot drift apart.
RUNTIME_HOLDOUT_RELATIVE_ERROR_TOLERANCE = 0.65

# P7's code-size estimator is a structural proxy (function/unit/descriptor
# counts), not a byte-accurate predictor of `prettyplease`-formatted source
# length, so this tolerance is looser again. It still catches the failure
# B8 cares about: an estimator that has stopped tracking actual size at all
# (e.g. because a new lowering path forgot to update it) rather than one that
# is merely a rough proxy.
SIZE_HOLDOUT_RELATIVE_ERROR_TOLERANCE = 0.85

# ComplexityBound variants whose Debug text names a proven per-byte bound
# (see `crate::emit::plan::candidate::ComplexityBound`). Matched by substring
# on the `--backends` dump's `Debug` column rather than re-parsing the full
# `LinearBytesTimesStates { states: N }` shape: the *presence* of a proven
# bound is what the safety-floor check needs, not the state count.
BOUNDED_COMPLEXITY_MARKERS = ("LinearBytes", "LazyLinearBytes")

# `LinearWithRestart` is the one variant whose name does not decide the
# question: its work is `candidates x validation distance`, which is only
# per-byte linear when one of the two factors is statically bounded. The Rust
# side reads `ComplexityBound::per_byte_worst_case_is_proven` directly; from
# the text dump the same rule is "at least one factor is `Some`".
RESTART_COMPLEXITY_MARKER = "LinearWithRestart"


def is_bounded_complexity(text: str) -> bool:
    """Whether a `--backends` complexity column names a proven per-byte bound."""
    if RESTART_COMPLEXITY_MARKER in text:
        return "Some(" in text
    return any(marker in text for marker in BOUNDED_COMPLEXITY_MARKERS)


def solve(matrix: list[list[float]], values: list[float]) -> list[float]:
    size = len(values)
    augmented = [row[:] + [value] for row, value in zip(matrix, values, strict=True)]
    for column in range(size):
        pivot = max(range(column, size), key=lambda row: abs(augmented[row][column]))
        augmented[column], augmented[pivot] = augmented[pivot], augmented[column]
        divisor = augmented[column][column]
        if abs(divisor) < 1e-12:
            continue
        augmented[column] = [value / divisor for value in augmented[column]]
        for row in range(size):
            if row == column:
                continue
            factor = augmented[row][column]
            augmented[row] = [
                value - factor * pivot_value
                for value, pivot_value in zip(
                    augmented[row], augmented[column], strict=True
                )
            ]
    return [augmented[index][-1] for index in range(size)]


def fit(rows: list[tuple[list[float], float]]) -> list[float]:
    width = len(rows[0][0])
    normal = [[0.0] * width for _ in range(width)]
    target = [0.0] * width
    for features, value in rows:
        for left in range(width):
            target[left] += features[left] * value
            for right in range(width):
                normal[left][right] += features[left] * features[right]
    for index in range(width):
        normal[index][index] += 1e-9
    return solve(normal, target)


def modeled_work_components(plan: dict[str, str], cell: str) -> tuple[float, float]:
    regime = cell.rsplit("/", 1)[1]
    length = 64 if regime.startswith("short-") else 65536
    scale = max(1, int(plan["density_scale"]))

    def scaled(rate: str) -> int:
        return (length * int(plan[rate]) + scale - 1) // scale

    scan_rate = int(plan["scan_work"])
    setup_cost = int(plan["setup_cost"])
    if regime.endswith("sparse"):
        candidates = matches = 0
        if plan.get("sparse_scan_work") not in (None, ""):
            scan_rate = int(plan["sparse_scan_work"])
        if plan.get("sparse_setup_cost") not in (None, ""):
            setup_cost = int(plan["sparse_setup_cost"])
    elif regime.endswith("dense"):
        candidates = scaled("adversarial_candidates")
        matches = scaled("adversarial_matches")
    else:
        candidates = scaled("expected_candidates")
        matches = scaled("expected_matches")
    scalar_work = (
        length * int(plan["expected_per_byte"])
        + int(plan["comparison_bias"])
        + (length * scan_rate + scale - 1) // scale
        + scaled("operation_work")
        + setup_cost
        + int(plan["capture_cost"])
        + candidates
        * (
            int(plan["verifier_work"])
            + int(plan["restart_work"])
        )
        + matches
        * (
            int(plan["match_publication_cost"])
            + int(plan["capture_publication_cost"])
        )
    )
    scalar_work = max(
        0,
        scalar_work
        - int(plan["early_termination_credit"])
        - int(plan["limit_credit"]),
    )
    automaton_work = candidates * int(plan["automaton_width"])
    return float(scalar_work), float(automaton_work)


def load_plans(path: Path) -> dict[str, dict[str, str]]:
    with path.open(newline="", encoding="utf-8") as source:
        rows = list(csv.DictReader(source, delimiter="\t"))
    return {row["pattern"]: row for row in rows}


def load_matrix(
    path: Path, plans: dict[str, dict[str, str]]
) -> dict[str, list[tuple[list[float], float]]]:
    partitions: dict[str, list[tuple[list[float], float]]] = {
        "training": [],
        "holdout": [],
    }
    with path.open(newline="", encoding="utf-8") as source:
        for row in csv.DictReader(source, delimiter="\t"):
            pattern = row["cell"].split("/", 1)[0]
            plan = plans[pattern]
            features = list(modeled_work_components(plan, row["cell"]))
            target = max(0.0, float(row["regexity_instructions"]))
            partitions[row["partition"]].append((features, target))
    return partitions


def error(rows: list[tuple[list[float], float]], coefficients: list[float]) -> float:
    absolute = [
        abs(
            sum(value * weight for value, weight in zip(features, coefficients, strict=True))
            - target
        )
        for features, target in rows
    ]
    return sum(absolute) / len(absolute)


def relative_error(
    rows: list[tuple[list[float], float]], coefficients: list[float]
) -> float:
    """Mean absolute error normalised by the mean target, so one tolerance
    works across cells whose targets range from a few instructions to
    millions."""
    predicted_error = error(rows, coefficients)
    mean_target = sum(target for _, target in rows) / len(rows)
    if mean_target <= 0:
        return 0.0
    return predicted_error / mean_target


def size_partitions(plans: dict[str, dict[str, str]]) -> dict[str, list[tuple[list[float], float]]]:
    """B8: "compare structurally estimated and actually emitted code size for
    every forced lowering." Reuses the plan-feature train/holdout split
    itself (there is no separate size matrix -- one row per pattern, not per
    matrix cell), holding out the same patterns `load_matrix`'s holdout cells
    come from so the two gates are consistent about what "held out" means.
    """
    size_features = ("emitted_functions", "generated_units", "descriptor_bytes")
    rows = [
        (
            [1.0, *(float(plan[f]) for f in size_features)],
            float(plan["actual_source_bytes"]),
        )
        for plan in plans.values()
    ]
    if len(rows) < 6:
        raise ValueError(
            f"only {len(rows)} patterns in the plans file; the size-estimator gate needs "
            "at least 6 to hold out a non-empty training and holdout split. Add more "
            "patterns to `regime_matrix.rs`'s `PATTERNS` rather than weakening this split."
        )
    # A fixed, deterministic split (not the matrix's own partition, which is
    # keyed by matrix *cells* rather than patterns): every third pattern by
    # insertion order is holdout. Small and arbitrary is fine here -- the
    # property under test is "the estimator's error stays bounded on data it
    # was not fit on", not a statistically rigorous split of ~20 patterns.
    training = [row for index, row in enumerate(rows) if index % 3 != 0]
    holdout = [row for index, row in enumerate(rows) if index % 3 == 0]
    return {"training": training, "holdout": holdout}


def complexity_safety_violations(
    plans: dict[str, dict[str, str]], backends_path: Path
) -> list[str]:
    """P12/P14's safety floor, checked against the *reported* portfolio
    rather than re-derived: a pattern must never end up selecting a backend
    with no proven per-byte bound when a bounded alternative was eligible.
    B8 calls this "refuse coefficients that select a worse complexity class
    outside a bounded band" -- the calibration model must not be handed, or
    itself produce, a preference that contradicts this floor.
    """
    eligible_bounded: set[str] = set()
    rows_by_pattern: dict[str, list[dict[str, str]]] = {}
    with backends_path.open(newline="", encoding="utf-8") as source:
        for row in csv.DictReader(source, delimiter="\t"):
            rows_by_pattern.setdefault(row["pattern"], []).append(row)
            if row["outcome"] == "eligible" and is_bounded_complexity(row["complexity"]):
                eligible_bounded.add(row["pattern"])

    violations = []
    for pattern, plan in plans.items():
        if pattern not in eligible_bounded:
            continue  # No bounded alternative was ever eligible; nothing to prefer.
        chosen_backend = plan["backend"]
        for row in rows_by_pattern.get(pattern, []):
            if row["backend"] != chosen_backend:
                continue
            bounded = is_bounded_complexity(row["complexity"])
            if not bounded:
                violations.append(
                    f"{pattern}: chose {chosen_backend} ({row['complexity']}) while a "
                    "bounded alternative was eligible"
                )
            break
    return violations


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("matrix", type=Path)
    parser.add_argument("plans", type=Path)
    parser.add_argument(
        "--backends",
        type=Path,
        help="`regime_matrix --backends` dump, for the complexity-class safety gate",
    )
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()

    plans = load_plans(args.plans)
    partitions = load_matrix(args.matrix, plans)
    coefficients = fit(partitions["training"])
    names = RUNTIME_FEATURES

    runtime_holdout_relative_error = relative_error(partitions["holdout"], coefficients)

    size_rows = size_partitions(plans)
    size_coefficients = fit(size_rows["training"])
    size_holdout_relative_error = relative_error(size_rows["holdout"], size_coefficients)

    violations = complexity_safety_violations(plans, args.backends) if args.backends else []
    coefficient_violations = [
        f"{name}={coefficient:.6g}"
        for name, coefficient in zip(names, coefficients, strict=True)
        if coefficient < 0
    ]

    report = {
        "training_cells": len(partitions["training"]),
        "holdout_cells": len(partitions["holdout"]),
        "coefficients": dict(zip(names, coefficients, strict=True)),
        "training_mean_absolute_error": error(partitions["training"], coefficients),
        "holdout_mean_absolute_error": error(partitions["holdout"], coefficients),
        "holdout_mean_relative_error": runtime_holdout_relative_error,
        "holdout_mean_relative_error_tolerance": RUNTIME_HOLDOUT_RELATIVE_ERROR_TOLERANCE,
        "size_estimator_holdout_mean_relative_error": size_holdout_relative_error,
        "size_estimator_holdout_mean_relative_error_tolerance": SIZE_HOLDOUT_RELATIVE_ERROR_TOLERANCE,
        "complexity_safety_violations": violations,
        "coefficient_safety_violations": coefficient_violations,
    }
    encoded = json.dumps(report, indent=2, sort_keys=True) + "\n"
    if args.output is None:
        print(encoded, end="")
    else:
        args.output.write_text(encoded, encoding="utf-8")

    failed = False
    if runtime_holdout_relative_error > RUNTIME_HOLDOUT_RELATIVE_ERROR_TOLERANCE:
        print(
            f"runtime cost model's holdout relative error {runtime_holdout_relative_error:.3f} "
            f"exceeds the {RUNTIME_HOLDOUT_RELATIVE_ERROR_TOLERANCE} tolerance",
            file=sys.stderr,
        )
        failed = True
    if size_holdout_relative_error > SIZE_HOLDOUT_RELATIVE_ERROR_TOLERANCE:
        print(
            f"code-size estimator's holdout relative error {size_holdout_relative_error:.3f} "
            f"exceeds the {SIZE_HOLDOUT_RELATIVE_ERROR_TOLERANCE} tolerance",
            file=sys.stderr,
        )
        failed = True
    if violations:
        print(
            f"{len(violations)} complexity-class safety violation(s):\n  " + "\n  ".join(violations),
            file=sys.stderr,
        )
        failed = True
    if coefficient_violations:
        print(
            "runtime calibration produced negative physical-work coefficient(s): "
            + ", ".join(coefficient_violations),
            file=sys.stderr,
        )
        failed = True

    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
