#!/usr/bin/env python3
"""Bind the complete bounded Count dispatch to explicit compiler evidence."""

import argparse
from collections import Counter, defaultdict
from pathlib import Path

from all_expression_instructions import REGIMES
from corpus_source_measure import ROOT, load, save
from expression_comparability import (
    ACTUAL, AUTHORIZATION, SYNTAX, Status, identity, inventory, reconciled_measurements,
    syntax_inventory,
)

DISPATCH = ROOT / "benches/performance_runs/sswork_bounded_count_dispatch.json.gz"


def update(path, measurement_paths=(), resources_path=None, census_path=None):
    report = load(path)
    expressions, _ = syntax_inventory()
    comparisons = inventory(census_path) if census_path else inventory()
    shards = report["shard_count"]
    partitions = report["partition_count"]
    if type(shards) is not int or type(partitions) is not int or shards <= 0 or partitions <= 0:
        raise ValueError("bounded dispatch dimensions must be positive integers")
    if (report["corpus"] != identity(ROOT / "expressions.json")
            or report["expressions"] != len(expressions)
            or report["declared_count_cells"] != len(expressions) * len(REGIMES)
            or len(report["partitions"]) != shards * partitions):
        raise ValueError("bounded dispatch source/counts differ")
    owners = defaultdict(list)
    for row in comparisons:
        digest = int(row["pattern_sha256"], 16)
        owners[digest % shards, (digest // shards) % partitions].append(row)
    seen = set()
    for partition in report["partitions"]:
        owner = partition["shard_index"], partition["partition_index"]
        if (type(owner[0]) is not int or type(owner[1]) is not int
                or not 0 <= owner[0] < shards or not 0 <= owner[1] < partitions):
            raise ValueError(f"invalid bounded partition coordinates: {owner}")
        if owner in seen:
            raise ValueError("duplicate bounded partition")
        seen.add(owner)
        rows = owners.pop(owner, [])
        if partition["declared_cells"] != len(rows) * len(REGIMES):
            raise ValueError(f"partition source ownership/count differs: {owner}")
        counts = Counter(row["status"] for row in rows)
        partition["comparison_statuses"] = {
            status: count * len(REGIMES) for status, count in counts.items()
        }
        partition["unsupported_comparison_cells"] = counts[Status.UNSUPPORTED] * len(REGIMES)
        partition["jobs_requiring_compile_or_measurement"] = (
            partition["declared_cells"] - partition["unsupported_comparison_cells"])
        partition["regexity_correctness_required_cells"] = partition["declared_cells"]
        partition["confirmed_comparable_by_operation_oracle"] = 0
        partition["measured_pairs"] = 0
    if owners:
        raise ValueError("bounded dispatch omitted expression owners")
    report["comparison_census_sources"] = [identity(SYNTAX), identity(census_path or ACTUAL)]
    report["comparison_authorization"] = AUTHORIZATION
    report["comparison_generator"] = identity(Path(__file__))
    report["expression_comparison_statuses"] = dict(Counter(row["status"] for row in comparisons))
    report["count_cell_comparison_statuses"] = {
        status: count * len(REGIMES)
        for status, count in report["expression_comparison_statuses"].items()
    }
    report["actual_compiler_statuses"] = {
        engine: dict(Counter(row[key]["status"] for row in comparisons))
        for engine, key in (("reference", "reference_compile"), ("regexity", "regexity_compile"))
    }
    report["regexity_correctness_required_cells"] = report["declared_count_cells"]
    report["confirmed_comparable_by_operation_oracle"] = 0
    report["comparison_census_scope"] = "Historical frontend census; not measured Count outcomes"
    report["measurement_reports"] = []
    report["measurement_scope"] = None
    report["observed_count_outcomes"] = {}
    if measurement_paths:
        reconciled = reconciled_measurements(
            measurement_paths, DISPATCH.parent / "sswork_all_expression_contracts.json.gz",
            comparisons, resources_path)
        partitions_by_owner = {
            (row["shard_index"], row["partition_index"]): row for row in report["partitions"]
        }
        for cell in reconciled["cells"].values():
            digest = int(comparisons[cell["expression_index"]]["pattern_sha256"], 16)
            partition = partitions_by_owner[digest % shards, (digest // shards) % partitions]
            if cell["status"] != "measured":
                continue
            old = comparisons[cell["expression_index"]]["status"]
            new = cell["comparison_eligibility"]
            partition["comparison_statuses"][old] -= 1
            if not partition["comparison_statuses"][old]:
                del partition["comparison_statuses"][old]
            partition["comparison_statuses"][new] = partition["comparison_statuses"].get(new, 0) + 1
            partition["measured_pairs"] += 1
            partition["confirmed_comparable_by_operation_oracle"] += 1
            partition["jobs_requiring_compile_or_measurement"] -= 1
        report["measurement_reports"] = reconciled["reports"]
        report["measurement_scope"] = reconciled["scope"]
        report["count_cell_comparison_statuses"] = dict(sum(
            (Counter(row["comparison_statuses"]) for row in report["partitions"]), Counter()))
        report["confirmed_comparable_by_operation_oracle"] = sum(
            row["measured_pairs"] for row in report["partitions"])
        report["observed_count_outcomes"] = dict(Counter(
            cell["status"] for cell in reconciled["cells"].values()))
    report["regexity_correctness_pending_cells"] = (
        report["declared_count_cells"] - report["confirmed_comparable_by_operation_oracle"])
    report["qualification"] = (
        "All 16,728 indices and 217,464 Count contracts retained across 192 bounded partitions. "
        "Only human-approved syntax-rejected comparisons are unsupported; all resource, native, "
        "tool and missing-evidence gaps remain. Source-generation acceptance is not generated-Rust "
        "validation, operation parity, paired measurement or a strict win."
        " Explicit measurement overlays are source-scoped and independently archive-verified; "
        "they do not update the historical expression-level compiler census."
    )
    save(path, report)
    return report["count_cell_comparison_statuses"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--dispatch", type=Path, default=DISPATCH)
    parser.add_argument("--measurement-report", type=Path, action="append", default=[])
    parser.add_argument("--resources", type=Path, help="independently pinned measurement tool identities")
    parser.add_argument("--compile-census", type=Path, help="source-bound census for this production pin")
    args = parser.parse_args()
    identity(args.dispatch)
    print(update(args.dispatch, args.measurement_report, args.resources, args.compile_census))


if __name__ == "__main__":
    main()
