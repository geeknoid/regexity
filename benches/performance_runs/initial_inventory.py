#!/usr/bin/env python3
"""Export every declared native job and corpus index without importing old wins.

Run with --output benches/performance_runs/initial_inventory.json.gz.
This is a source inventory, not compilation, oracle or instruction evidence.
"""

import argparse
from collections import Counter
import importlib.util
import json
from pathlib import Path
import re
import sys
import tomllib

from all_expression_instructions import REGIMES, command, identity, inside
from corpus_source_measure import ROOT, load, save, sha
from expression_comparability import syntax_inventory
import p12_replay
import source_axis_inventory

HERE = Path(__file__).resolve().parent
BENCHES = ROOT / "crates/regexity/benches"


def collector(directory):
    path = ROOT / "tools" / directory / "run.py"
    sys.path.insert(0, str(path.parent))
    spec = importlib.util.spec_from_file_location(directory.replace("-", "_"), path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def source_names(filename, macro):
    text = (BENCHES / filename).read_text().split(macro + "! {", 1)[1]
    return re.findall(r'^\s*\w+,\s*"([^"]+)",', text, re.MULTILINE)


def native_jobs(declared):
    bounded = collector("official-bounded")
    api = collector("official-api-suite")
    operation = collector("official-operation-suite")
    jobs = {target["name"]: [] for target in declared["targets"]}

    def add(target, selector, **fields):
        jobs[target].append({
            "id": f"official/{target}/{selector}", "selector": str(selector),
            "status": "unmeasured", "parity": "not_run", "regexity_ir": None,
            "regex_ir": None, **fields,
        })

    for target in bounded.TARGETS:
        for selector in bounded.registry(target):
            # These two source tables count engine/variant jobs, not logical pairs.
            variants = bounded.TARGETS[target][2] if target in (
                "backend_attribution", "alternation_candidate_attribution") else (None,)
            for variant in variants:
                add(target, f"{selector}/{variant}" if variant else selector,
                    variant=variant)
    for target in api.TARGETS:
        for row in api.registry(target):
            add(target, row["selector"], contract=row)
    for target in operation.TARGETS:
        for selector in operation.selectors(target):
            add(target, selector)
    for name in source_names("suite.rs", "sherlock_suite"):
        add("sherlock", name, operation="Count")
    for filename in ("stress_suite.rs", "stress2_suite.rs", "stress3_suite.rs"):
        for name in source_names(filename, "stress_cases"):
            add("stress_gungraun", name, operation="Count")
    add("stress_gungraun", "large_literal_set", operation="Count")
    add("literal_set", "dictionary", operation="Count",
        reference_status="missing_original_reference")

    for row in source_axis_inventory.memory():
        add("memory", row["regime"], metric="peak_live_heap_bytes",
            matching_ir=False, contract=row)
    for row in source_axis_inventory.compile_size():
        for target in ("compile_time", "codegen"):
            add(target, row["regime"], matching_ir=False,
                metric="generated_rust_bytes" if target == "compile_time" else "compiler_ir",
                contract=row)
    for row in source_axis_inventory.batch():
        add("batch_economics", row["id"].removeprefix("batch_economics/"),
            matching_ir=row["grain"] == "native_runtime_source_cell", contract=row)

    thresholds = load(HERE / "count_family_threshold_evidence.json")
    count = next(target for target in declared["targets"]
                 if target["name"] == "count_family_attribution")
    for family in thresholds["families"]:
        for length in family["points"]:
            for density in count["densities"]:
                for variant in count["variants"]:
                    add("count_family_attribution",
                        f"{family['name']}/{length}/{density}/{variant}",
                        threshold_evidence_source=thresholds["source_commit"],
                        threshold_status="pinned_extraction_not_current_planner_validation")
        for variant in ("selected", "common-prefix", "literal-set"):
            add("count_family_attribution", f"{family['name']}/compiler/{variant}",
                matching_ir=False)
    for shard in range(3):
        for row in p12_replay.inventory(shard):
            add("p12_family_attribution", row["id"], contract=row,
                matching_ir=row["kind"] == "runtime")
    pike = next(target for target in declared["targets"]
                if target["name"] == "pike_count_attribution")
    for scope in pike["scopes"]:
        for case in scope["cases"]:
            for length in scope["lengths"]:
                for regime in scope["regimes"]:
                    for variant in scope["variants"]:
                        add("pike_count_attribution",
                            f"{scope['name']}/{case}/{length}/{regime}/{variant}",
                            pointer_boundary=scope.get("all_pointer_boundary", False)
                            or variant == "count-cps")

    expected = {
        "sherlock": 39, "features": 157, "literal_set": 1, "memory": 22,
        "performance": 64, "reverse_gungraun": 96, "stress_gungraun": 30,
        "compile_time": 23, "codegen": 23, "command_gungraun": 0,
        "regime_matrix": 154, "backend_attribution": 14,
        "alternation_candidate_attribution": 12, "operation_attribution_gungraun": 63,
        "count_family_attribution": 300, "p12_family_attribution": 1344,
        "pike_attribution": 161, "pike_count_attribution": 1872,
        "bounded_cps_attribution": 84, "cps_bound_attribution": 15,
        "reduced_regressions": 12, "batch_economics": 1288,
    }
    observed = {target: len(rows) for target, rows in jobs.items()}
    if observed != expected:
        raise ValueError(f"native source census changed: {observed}")
    identifiers = [row["id"] for rows in jobs.values() for row in rows]
    if len(identifiers) != len(set(identifiers)):
        raise ValueError("duplicate native job identity")
    return jobs


def inventory(output):
    declared_path = HERE / "native_source_inventory.json"
    declared = load(declared_path)
    cargo = ROOT / "crates/regexity/Cargo.toml"
    targets = tomllib.loads(cargo.read_text())["bench"]
    if {row["name"] for row in targets} != {row["name"] for row in declared["targets"]}:
        raise ValueError("native inventory does not cover every Cargo benchmark")
    bindings = {
        declared["authority"]["path"]: declared["authority"]["sha256"],
        **declared["companion_source_sha256"],
        **{row["source"]: row["source_sha256"] for row in declared["targets"]},
    }
    for relative, expected in bindings.items():
        if sha((ROOT / relative).read_bytes()) != expected:
            raise ValueError(f"native source needs reenumeration: {relative}")
    expressions, failures = syntax_inventory()
    contracts_path = HERE / "sswork_all_expression_contracts.json.gz"
    contracts = load(contracts_path)
    if (contracts["corpus"] != identity(ROOT / "expressions.json")
            or contracts["regimes"] != list(REGIMES)):
        raise ValueError("corpus contract source or regimes changed")
    by_id = {row["id"]: row for row in contracts["cells"]}
    if len(by_id) != len(expressions) * len(REGIMES) or len(by_id) != len(contracts["cells"]):
        raise ValueError("corpus contracts missing or duplicated")
    rows = []
    for index, expression in enumerate(expressions):
        digest = sha(expression["expression"].encode())
        identifiers = [f"all-expressions/{index}/{regime}/count" for regime in REGIMES]
        for identifier in identifiers:
            row = by_id[identifier]
            if row["expression_index"] != index or row["pattern_sha256"] != digest:
                raise ValueError(f"corpus contract identity changed: {identifier}")
        rows.append({
            "index": index, "pattern_sha256": digest, "source_engine": expression["engine"],
            "cell_ids": identifiers, "status": "unmeasured", "parity": "not_run",
            "reference_syntax": "rejected" if index in failures else "parsed",
            "syntax_diagnostic": failures[index]["error"] if index in failures else None,
            "actual_current_compilation": "not_run", "regexity_correctness_required": True,
        })
    jobs = native_jobs(declared)
    report = {
        "schema": "regexity-initial-inventory-v1",
        "production_ref": command("git", "rev-parse", "HEAD"),
        "generator": identity(Path(__file__)),
        "sources": [identity(cargo), identity(declared_path), identity(contracts_path),
                    identity(ROOT / "expressions.json")],
        "verified_native_source_bindings": bindings,
        "native_targets": [dict(target, jobs=jobs[target["name"]],
                                declared_contract=next(row for row in declared["targets"]
                                                       if row["name"] == target["name"]))
                           for target in targets],
        "expressions": rows,
        "summary": {
            "native_targets": len(targets),
            "native_records_by_target": {target: len(cells) for target, cells in jobs.items()},
            "native_records_are_mixed_grain_not_comparable_pairs": True,
            "expression_entries": len(expressions), "count_regimes": list(REGIMES),
            "corpus_count_cells": len(by_id), "syntax_rejections": len(failures),
            "origin_engines": dict(Counter(row["engine"] for row in expressions)),
            "current_measured_pairs": 0, "current_correctness_confirmed": 0,
            "global_strict_win": False,
        },
        "comparison_rules": declared["rules"],
        "qualification": "Every native membership and expression index retained. Source syntax "
                         "parsing is not actual engine compilation or operation parity. Declared "
                         "thresholds are pinned extraction facts, not current planner validation. "
                         "No historical instruction or correctness result is imported. Native "
                         "records mix runtime variants, engine wrappers and nonmatching axes; "
                         "their sum is never a comparable-pair denominator.",
    }
    save(inside(output), report)
    print(json.dumps(report["summary"], sort_keys=True))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True)
    inventory(parser.parse_args().output)
