#!/usr/bin/env python3
"""Replay the original native P12/CPS extensions with their strict source adapters."""

import argparse
from collections import Counter
import os
from pathlib import Path
import subprocess
import sys
from types import SimpleNamespace
import uuid

from family_replay import compact_result, load, materialize
from pike_native import (
    ROOT, add_stage_arguments, commit_checkpoint, configure_stage, native_profiles, sha, write_json,
)

RUNS = ROOT / "benches/performance_runs"
SOURCE = RUNS / "pike_extensions_family_cf08416.json.gz"


def extension_guard(args, reference, env, source):
    sys.path.insert(0, str(ROOT / "tools"))
    from native_source import FrozenSource
    args.expected_source_fingerprint = args.expected_source_sha256
    return FrozenSource(args, reference, ROOT / "tools", env, extra=(
        Path(__file__), RUNS / "pike_suite_extensions.py", RUNS / "p12_replay.py",
        RUNS / "family_replay.py", RUNS / "canonical_inventory.py", source,
        RUNS / "cps_geometric_baseline.json.gz",
    ))


def focused_extension(cell, inputs, work, env, guard, source_contract=None):
    data = materialize(inputs[cell["input_recipe_ref"]])
    if sha(data) != cell["input_sha256"]:
        raise ValueError(f"original extension input differs: {cell['id']}")
    directory = work / uuid.uuid4().hex
    directory.mkdir(parents=True)
    haystack = directory / "input.txt"
    haystack.write_bytes(data)
    output = directory / "measurement"
    invocation = [
        sys.executable, str(ROOT / "tools/focused-instructions/run.py"),
        "--pattern", cell["pattern"], "--haystack", str(haystack),
        "--regime", cell["regime"], "--output", str(output),
        "--iterations", str(cell["iterations"]), "--operations", cell["operation"],
        "--target-dir", env["CARGO_TARGET_DIR"],
    ]
    if source_contract is not None:
        invocation += ["--source-contract", source_contract]
    for option in ("force_backend", "force_operation"):
        if cell.get(option):
            invocation += ["--" + option.replace("_", "-"), cell[option]]
    guard.assert_frozen()
    with (directory / "driver.log").open("w") as log:
        result = subprocess.run(invocation, cwd=ROOT, env=env, stdout=log,
                                stderr=subprocess.STDOUT, check=False)
    guard.assert_frozen()
    if sha(haystack.read_bytes()) != cell["input_sha256"]:
        raise ValueError("extension input changed during its native invocation")
    if result.returncode:
        return {"status": "compile_or_collection_failure", "parity": "not_run",
                "tool_exit_code": result.returncode,
                "diagnostic_sha256": sha((directory / "driver.log").read_bytes())}
    pair, parity, provenance = compact_result(output, cell["operation"])
    profiles = native_profiles(output / "gungraun")
    if len(profiles) != 2:
        raise ValueError("original extension does not have exactly two native engine regions")
    records = {}
    for engine in ("regexity", "reference"):
        matches = [record for record in profiles
                   if f"/{engine}.{cell['operation']}/" in "/" + record["profile"]]
        if len(matches) != 1 or matches[0]["Ir"] != pair[engine]:
            raise ValueError("extension scalar differs from its retained native region")
        records[engine] = matches[0]
    prefix = "family_candidate" if guard.args.stage == "candidate" else "final"
    return {
        "status": "measured", "parity": "matched", "parity_evidence": parity,
        prefix + "_regexity_ir": pair["regexity"],
        prefix + "_reference_ir": pair["reference"], prefix + "_profiles": records,
        prefix + "_provenance": provenance,
        "executable_sha256": provenance["executable_identity"]["sha256"],
        "executable_attestation": provenance["executable_identity"],
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    add_stage_arguments(parser)
    parser.add_argument("--group", action="append", choices=("p12", "cps"), required=True)
    parser.add_argument("--work", type=Path, required=True)
    parser.add_argument("--publish", type=Path, required=True)
    parser.add_argument("--commit-checkpoints", action="store_true")
    args = parser.parse_args()
    reference, fingerprint = configure_stage(parser, args)
    if args.print_source_fingerprint:
        print(fingerprint)
        return
    if args.stage == "baseline":
        parser.error("extension baselines are retained, not overwritten")
    sys.path.insert(0, str(ROOT / "tools"))
    from native_source import writable_output
    output = writable_output(args.publish)
    work = args.work.resolve()
    if not work.is_relative_to(ROOT / "target"):
        parser.error("extension work must remain inside target")
    work.mkdir(parents=True, exist_ok=True)
    source = load(SOURCE)
    cells = [dict(cell, status="awaiting_original_extension_adapter", parity="not_run",
                  family_candidate_ir=None, final_regexity_ir=None) for cell in source["cells"]]
    if len(cells) != 36:
        raise ValueError("the exact original 36 extension memberships are missing")
    env = dict(os.environ, RUSTC_WRAPPER="", CARGO_BUILD_JOBS="1", REGEXITY_MUTANTS="1",
               CARGO_TARGET_DIR=str(ROOT / "target/pike-extension-focus-build"))
    guard = extension_guard(args, reference, env, SOURCE)
    report = {
        "schema": "regexity-cell-results-v1", "stage": args.stage,
        "comparison_stage": args.stage, "native_source_identity": guard.identity,
        "measurement": "actual warmed Gungraun named-region Ir; no subtraction",
        "cells": cells, "inputs": source["inputs"], "group_filter": sorted(set(args.group)),
        "scope": "20 original native P12 and nine compile-time CPS wrappers; seven suite "
                 "memberships are collected by the separate declared-operation adapter",
    }

    def checkpoint():
        guard.assert_frozen()
        report["summary"] = dict(Counter(cell["status"] for cell in cells))
        write_json(output, report)
        if args.commit_checkpoints:
            commit_checkpoint()

    checkpoint()
    prefix = "family_candidate" if args.stage == "candidate" else "final"
    if "p12" in args.group:
        import p12_replay
        originals = {cell["id"]: cell for cell in cells
                     if cell["id"].startswith("baseline/p12_family_attribution/")}
        native_cells = p12_replay.historical_memberships(originals)
        if len(native_cells) != 20:
            raise ValueError("original native P12 source membership differs")
        for cell in native_cells:
            for key in ("pattern", "operation", "input_sha256", "native_contract"):
                if cell[key] != originals[cell["id"]][key]:
                    raise ValueError(f"native P12 extension contract differs: {cell['id']}: {key}")
        native_output = work / "p12.json"
        native = {"schema": "regexity-p12-native-v1", "stage": args.stage,
                  "selection": "explicit historical memberships with verified unchanged current contracts",
                  "cells": native_cells}
        p12_replay.execute(SimpleNamespace(
            stage=args.stage, output=native_output, work=work / "p12-work",
            target_dir=ROOT / "target/pike-extension-p12-build", resume=False,
            production_ref=reference, expected_source_fingerprint=fingerprint,
            approved_combined_source_ref=args.approved_combined_source_ref,
        ), native)
        report["p12_source_identity"] = native["native_source_identity"]
        for current in native["cells"]:
            destination = originals[current["id"]]
            for key, value in current.items():
                if key.startswith(prefix + "_") or key in (
                        "status", "parity", "executable_sha256", "executable_record",
                        "engine_profiles", "generated_source_sha256",
                        "current_native_key", "historical_membership"):
                    destination[key] = value
            destination["native_iterations"] = 1
        checkpoint()
    if "cps" in args.group:
        corrected = load(RUNS / "cps_geometric_baseline.json.gz")
        native = {cell["id"]: cell for cell in corrected["cells"]}
        selected = [cell for cell in cells if cell["id"].startswith("baseline/cps_bound_geometric/")]
        if len(selected) != 9:
            raise ValueError("the original nine native CPS source contracts are missing")
        for cell in selected:
            original = native[cell["id"]]
            for key in ("pattern", "operation", "input_sha256", "iterations"):
                if cell[key] != original[key]:
                    raise ValueError(f"native CPS source contract differs: {cell['id']}: {key}")
            cell.update(focused_extension(
                cell, source["inputs"], work / "cps", env, guard, source_contract="cps-bound"))
            cell["evidence_scope"] = "original_compiletime_cps_bound_wrapper_not_generic_proxy"
            cell["baseline_comparability"] = (
                "legacy owner baseline retained separately; the previously declared "
                "corrected cps-bound adapter is not a replacement baseline")
            checkpoint()
    checkpoint()
    requested = tuple("baseline/" + family + "/" for group, family in (
        ("p12", "p12_family_attribution"), ("cps", "cps_bound_geometric"))
        if group in args.group)
    return int(any(cell["status"] != "measured" for cell in cells
                   if cell["id"].startswith(requested)))


if __name__ == "__main__":
    raise SystemExit(main())
