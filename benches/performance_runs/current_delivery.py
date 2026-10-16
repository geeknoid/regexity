#!/usr/bin/env python3
"""Publish compact current accounting and refresh the existing delivery inventory."""

import argparse
from collections import Counter
import json
from pathlib import Path
import subprocess

from current_snapshot import production_identity
from family_replay import ROOT, load, save, sha


HERE = Path(__file__).resolve().parent
PIN = "a7f6c029b9ecd0fbd91a2a3084b9837a0275981d"


def accounting(cells):
    return {
        "canonical_cells": len(cells),
        "statuses": dict(sorted(Counter(row["status"] for row in cells).items())),
        "comparisons": dict(sorted(Counter(
            row["comparison"] for row in cells if row.get("comparison")).items())),
        "missing_counters": sum(row.get("final_regexity_ir") is None for row in cells),
    }


def file_record(path, kind):
    raw = (ROOT / path).read_bytes()
    return {"path": path, "sha256": sha(raw), "bytes": len(raw), "kind": kind}


def publish(state, rejected):
    identity = production_identity(PIN)
    snapshot = load(HERE / "current_snapshot.json.gz")
    if snapshot["production_ref"] != PIN:
        raise ValueError("snapshot source pin differs from frozen production")
    if snapshot["production_fingerprint"] != identity["production_fingerprint"]:
        raise ValueError("snapshot production fingerprint differs")
    cells = snapshot["cells"]
    if len(cells) != 41154 or len({row["id"] for row in cells}) != 41154:
        raise ValueError("snapshot must preserve all 41154 unique canonical cells")
    if len(snapshot["expressions"]) != 16728:
        raise ValueError("snapshot must preserve all 16728 expression identities")
    runtime = load(HERE / "current_a7_runtime_gates.json")
    compiler = load(HERE / "current_a7_compiler_gates.json")
    additional = load(HERE / "current_a7_additional_scope_gates.json")
    summary = {
        "schema": "regexity-current-delivery-summary-v1",
        **identity,
        "collector_state": state,
        "final": state == "terminal",
        "current": {
            "all": accounting(cells),
            "original_count": accounting([
                row for row in cells if row["family"] == "corpus_losses"]),
            "other_native": accounting([
                row for row in cells if row["family"] != "corpus_losses"]),
        },
        "historical": {
            "baseline_source_ref": snapshot["baseline_source_ref"],
            "baseline_regexity_counter_records": sum(
                row["baseline_regexity_ir"] is not None for row in cells),
            "baseline_reference_counter_records": sum(
                row["baseline_reference_ir"] is not None for row in cells),
            "qualification": "Archived exact-contract counters, not current measurements.",
            "isolated_cohorts": {
                "count": 6, "current": False,
                "qualification": "Historical isolated production cohorts are not frozen-a7 evidence.",
            },
        },
        "current_gates": {
            "runtime": runtime["runtime_totals"],
            "compiler": compiler["summary"],
            "prior_failure_classification": {
                "configuration": 2, "structural": 5, "unresolved": 92,
                "qualification": "Prior classification only; all 99 current failures remain active.",
            },
            "additional_package_scope": {
                "source": "benches/performance_runs/current_a7_additional_scope_gates.json",
                "gates": additional["gates"],
                "distinct_from_registered_runtime_targets": True,
            },
        },
        "lifecycle_blockers": {
            "collectors_terminal": state == "terminal",
            "rejected_result_paths": rejected,
            "historical_git_objects": (
                "Shallow checkout may lack historical refs required by two provenance tests; "
                "no source guard bypass is permitted."),
            "python_environment": {
                "pytest": "unavailable", "mypy": "unavailable", "ruff": "unavailable",
                "attested_resume": "blocked: required Valgrind executable is absent",
            },
        },
        "replay": {
            "source_ref": PIN,
            "entrypoint": "python benches/performance_runs/current_snapshot.py",
            "arguments": ["--source-ref", PIN, "--update-expressions"],
            "result_paths": [
                str(path.relative_to(ROOT))
                for path in sorted(HERE.glob("current_a7_count_shard*.json"))
                if str(path.relative_to(ROOT)) not in rejected
            ] + [
                str(path.relative_to(ROOT))
                for path in sorted(HERE.glob("current_a7_native_recovery_checkpoint_shard*.json.gz"))
            ] + [
                "benches/performance_runs/current_a7_stress_native.json.gz",
                "benches/performance_runs/current_a7_original_regimes.json.gz",
            ],
            "result_argument": "Append --results PATH for each result_paths entry.",
            "foreign_worker_git_objects_required": False,
        },
    }
    save(HERE / "current_delivery_summary.json", summary)
    index_path = HERE / "central_delivery_files.json"
    index = load(index_path)
    changed = set(subprocess.check_output(
        ["git", "diff", "--name-only", PIN, "--"], cwd=ROOT, text=True).splitlines())
    changed.update(subprocess.check_output(
        ["git", "ls-files", "--others", "--exclude-standard"], cwd=ROOT, text=True).splitlines())
    inventory = {record["path"] for record in index["files"]}
    for record in index["files"]:
        if record["path"] in changed:
            record.update(file_record(record["path"], record["kind"]))
    supplement_path = HERE / "current_delivery_files.json"
    excluded = {str(path.relative_to(ROOT)) for path in (index_path, supplement_path)}
    supplement = {
        "schema": "regexity-current-delivery-files-v1", "production_ref": PIN,
        "base_inventory": str(index_path.relative_to(ROOT)),
        "base_inventory_paths": len(index["files"]),
        "base_fixture_dependencies": len(index["existing_baseline_fixture_dependencies"]),
        "files": [
            file_record(path, "current_tool_or_compact_evidence")
            for path in sorted(changed - inventory - excluded)
        ],
        "hash_policy": "Both inventory indexes exclude their own cyclic hashes.",
    }
    index["current_supplement"] = str(supplement_path.relative_to(ROOT))
    save(index_path, index)
    save(supplement_path, supplement)
    print(json.dumps({"current": summary["current"], "collector_state": state}, sort_keys=True))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--collector-state", choices=("active", "terminal"), default="active")
    parser.add_argument("--rejected-result", action="append", default=[])
    args = parser.parse_args()
    for path in args.rejected_result:
        if not (ROOT / path).resolve().is_relative_to(ROOT):
            parser.error("rejected result paths must remain inside the repository")
    publish(args.collector_state, args.rejected_result)


if __name__ == "__main__":
    main()
