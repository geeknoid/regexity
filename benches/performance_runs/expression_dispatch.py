#!/usr/bin/env python3
"""Bind the complete bounded Count dispatch to explicit compiler evidence."""

import argparse
from collections import Counter, defaultdict
from pathlib import Path

from all_expression_instructions import REGIMES
from corpus_source_measure import ROOT, load, save
from expression_comparability import (
    ACTUAL, AUTHORIZATION, SYNTAX, Status, identity, inventory, syntax_inventory,
)

DISPATCH = ROOT / "benches/performance_runs/sswork_bounded_count_dispatch.json.gz"


def update(path):
    report = load(path)
    expressions, _ = syntax_inventory()
    comparisons = inventory()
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
    report["comparison_census_sources"] = [identity(SYNTAX), identity(ACTUAL)]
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
    report["qualification"] = (
        "All 16,728 indices and 217,464 Count contracts retained across 192 bounded partitions. "
        "Only human-approved syntax-rejected comparisons are unsupported; all resource, native, "
        "tool and missing-evidence gaps remain. Source-generation acceptance is not generated-Rust "
        "validation, operation parity, paired measurement or a strict win."
    )
    save(path, report)
    return report["count_cell_comparison_statuses"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--dispatch", type=Path, default=DISPATCH)
    args = parser.parse_args()
    identity(args.dispatch)
    print(update(args.dispatch))


if __name__ == "__main__":
    main()
