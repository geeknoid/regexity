#!/usr/bin/env python3
"""Original performance/regime adapter, independent of the common dispatcher."""

import argparse
from collections import Counter, defaultdict
import importlib.util
import json
import os
from pathlib import Path
import re
import sys

from current_snapshot import compact_cell, production_identity, validate_report
from current_native_adapter import compact_contexts
from family_replay import ROOT, load, materialize, save, sha

sys.path.insert(0, str(ROOT / "tools"))
from native_source import (
    NativeBuildFailure, NativeProfileFailure, add_stage_arguments, configure_stage,
)

PACKAGE = ROOT / "tools/original-regimes-warmed"
REGISTRY = Path(__file__).resolve().parent / "canonical_registry.json.gz"
FAMILIES = {"performance", "regime", "regime_matrix"}


def collector():
    spec = importlib.util.spec_from_file_location("original_regimes_runner", PACKAGE / "run.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def native_case(original):
    if original["family"] not in FAMILIES:
        return None
    if original["family"] == "regime":
        return "regime", original["source_cell"]
    if original["family"] == "regime_matrix":
        key = original["native_key"].split("/")
        if len(key) != 4 or key[0] != "regime_matrix" or key[3] not in ("regex", "regexity"):
            raise ValueError("original native regime key differs")
        return "regime", "/".join(key[1:3])
    if original["grain"] == "operation_cell":
        return "performance", original["source_cell"]
    descriptor = original["native_descriptor"]["gungraun_id"]
    if descriptor == "binary":
        return "performance", "binary"
    match = re.fullmatch(r"scenarios_(\d+)", descriptor)
    if match is None:
        raise ValueError("original performance descriptor differs")
    return "performance", match[1]


def result_row(original, measured, args):
    parity = measured["parity"]
    recipe = original.get("input_recipe")
    if recipe is None:
        recipe = args.registry["inputs"][original["input_recipe_ref"]]
    data = materialize(recipe)
    if (sha(data) != original["input_sha256"] or len(data) != original["input_bytes"]
            or parity["input_sha256"] != original["input_sha256"]
            or parity["input_bytes"] != original["input_bytes"]):
        raise ValueError(f"original source materialization differs from canonical input: {original['id']}")
    if original.get("public_answer") is not None:
        if parity["regexity"] != original["public_answer"] * parity["iterations"]:
            raise ValueError("original source result differs from canonical public answer")
    expected_name = (original.get("source_cell")
                     if original["grain"] == "operation_cell" else None)
    if expected_name is not None and parity["name"] != expected_name:
        raise ValueError("original native scenario name differs from canonical source cell")
    if original["family"] == "performance" and original["grain"] == "native_engine_record":
        name = "/".join(original["native_key"].split("/")[3:])
        if name != parity["name"]:
            raise ValueError("original native performance name differs")
    repetitions = parity["iterations"]
    profiles = {engine: dict(raw) for engine, raw in measured["profiles"].items()}
    ours, other = profiles["regexity"]["Ir"], profiles["reference"]["Ir"]
    identity = measured["source_identity"]
    return {
        "status": "measured", "parity": "matched", "parity_evidence": parity,
        "final_regexity_ir": ours, "current_regex_ir": other, "final_reference_ir": other,
        "final_raw_profiles": profiles,
        "comparison": "win" if ours < other else "loss" if ours > other else "tie",
        "measured_native_repetitions": repetitions,
        "native_reduction": {
            "integer_divisor": repetitions, "subtraction": False,
            "regexity_ir": ours // repetitions, "reference_ir": other // repetitions,
            "derived_only": True,
        },
        "provenance": {
            "production_ref": args.production_ref,
            "production_fingerprint": args.expected_source_fingerprint,
            "source_sha256": identity["source_sha256"], "tools": identity["tools"],
            "environment": identity["environment"],
            "executables": {"paired": measured["artifact"]["sha256"]},
            "executable": measured["artifact"],
            "executable_mode": "0o555", "private_directory_mode": "0o700",
            "compile_options": {"original_functions": measured["recipe"]["functions"],
                                "force_backend": original.get("force_backend"),
                                "force_operation": original.get("force_operation")},
            "input_sha256": parity["input_sha256"],
            "measurement": measured["measurement"], "original_recipe": measured["recipe"],
            "commands": measured["commands"],
        },
    }


def restore_actual_region_counters(report):
    """Migrate the initial explicit raw_Ir records without inventing measurements."""
    for row in report["cells"]:
        if row["status"] != "measured":
            continue
        profiles = row["final_raw_profiles"]
        repetitions = row["parity_evidence"]["iterations"]
        for engine, field in (("regexity", "final_regexity_ir"),
                              ("reference", "final_reference_ir")):
            profile = profiles[engine]
            actual = profile.get("raw_Ir", profile["Ir"])
            if "reduction" in profile:
                reduction = profile["reduction"]
                if (reduction != {"integer_divisor": repetitions, "subtraction": False}
                        or profile["Ir"] != actual // repetitions
                        or row[field] != profile["Ir"]):
                    raise ValueError("legacy native reduction metadata differs from retained raw Ir")
            elif profile["Ir"] != actual or row[field] != actual:
                raise ValueError("actual native profile counter differs from its row")
            profile["Ir"] = actual
            profile.pop("raw_Ir", None)
            profile.pop("reduction", None)
            row[field] = actual
        ours, other = row["final_regexity_ir"], row["final_reference_ir"]
        row["current_regex_ir"] = other
        row["comparison"] = "win" if ours < other else "loss" if ours > other else "tie"
        row["native_reduction"] = {
            "integer_divisor": repetitions, "subtraction": False,
            "regexity_ir": ours // repetitions, "reference_ir": other // repetitions,
            "derived_only": True,
        }


def checkpoint(args, report):
    compact_contexts(report)
    report["summary"] = {
        "canonical_cells": len(report["cells"]),
        "statuses": dict(Counter(row["status"] for row in report["cells"])),
        "comparisons": dict(Counter(row["comparison"] for row in report["cells"]
                                    if row.get("comparison"))),
    }
    save(args.output, report)


def complete_pair_directory(directory):
    candidate = directory
    attempt = 0
    while (not (candidate / "measurement.json").exists()
           and any((candidate / engine).exists() for engine in ("regexity", "reference"))):
        attempt += 1
        candidate = directory.with_name(f"{directory.name}-attempt-{attempt}")
    return candidate


def run_regimes(cells, originals, args, report):
    """Dispatcher contract: run_regimes(cells, originals_by_id, args, report)."""
    runner = collector()
    if not hasattr(args, "registry"):
        args.registry = load(REGISTRY)
    groups = defaultdict(list)
    for row in cells:
        key = native_case(originals[row["id"]])
        if key is not None and row["status"] != "measured":
            groups[key].append(row)
    # Source performance cells use names; resolve through the original native registry.
    index_by_name = {}
    for original in args.registry["cells"]:
        if original["family"] == "performance" and original["grain"] == "native_engine_record":
            index_by_name["/".join(original["native_key"].split("/")[3:])] = native_case(original)[1]
    resolved = defaultdict(list)
    for (suite, case), rows in groups.items():
        if suite == "performance" and not case.isdecimal() and case != "binary":
            case = index_by_name[case]
        resolved[suite, case].extend(rows)
    for (suite, case), rows in sorted(resolved.items(),
                                     key=lambda entry: (entry[0][0] != "regime", "long" not in entry[0][1],
                                                        entry[0][1])):
        args.suite, args.case = suite, case
        directory = args.work / "original-regimes" / sha(f"{suite}/{case}".encode())
        try:
            first_directory = complete_pair_directory(directory / "repeat1")
            if first_directory != directory / "repeat1":
                for row in rows:
                    row.setdefault("attempts", []).append({
                        "status": "collection_interrupted",
                        "reason": "retain incomplete paired artifacts; restart unchanged original workload",
                        "original_directory": str(directory / "repeat1"),
                        "retry_directory": str(first_directory),
                    })
            first = runner.measure(args, first_directory, 1)
            native = first
            if suite == "regime" and min(profile["Ir"] for profile in first["profiles"].values()) <= 1024:
                native = runner.measure(args, complete_pair_directory(directory / "repeat128"), 128)
            for row in rows:
                original = originals[row["id"]]
                measured = native if original["family"] == "regime_matrix" else first
                row.update(result_row(original, measured, args))
                row.pop("reason", None)
                report["source_unchanged"] = True
        except NativeBuildFailure as error:
            for row in rows:
                row.update(status="compile_failure", reason=str(error))
        except NativeProfileFailure as error:
            for row in rows:
                row.update(status="collection_failure", reason=str(error),
                           native_exit_code=error.returncode)
        checkpoint(args, report)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    add_stage_arguments(parser)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--work", type=Path, required=True)
    parser.add_argument("--target-dir", type=Path, required=True)
    parser.add_argument("--performance-target-dir", type=Path)
    parser.add_argument("--resume", action="store_true")
    parser.add_argument("--extend-adapters", action="store_true",
                        help="preserve validated same-source measurements across adapter updates")
    parser.add_argument("--plan-only", action="store_true")
    args = parser.parse_args()
    reference = configure_stage(parser, args)
    if reference is None:
        return
    if args.stage != "final":
        parser.error("current original regime collection requires approved final stage")
    if args.extend_adapters and not args.resume:
        parser.error("--extend-adapters requires --resume")
    args.production_ref = reference
    for field in ("output", "work", "target_dir"):
        path = getattr(args, field).resolve()
        if not path.is_relative_to(ROOT):
            parser.error("all paths must remain within the checkout")
        setattr(args, field, path)
    if args.performance_target_dir is not None:
        args.performance_target_dir = args.performance_target_dir.resolve()
        if not args.performance_target_dir.is_relative_to(ROOT / "target"):
            parser.error("the separate performance cache must remain below target/")
    args.work.mkdir(parents=True, exist_ok=True)
    args.registry = load(REGISTRY)
    originals = {row["id"]: row for row in args.registry["cells"] if row["family"] in FAMILIES}
    identity = production_identity(reference)
    recipes = {}
    rows = [compact_cell(original, {}, recipes, {}) for original in originals.values()]
    report = {
        "schema": "regexity-cell-results-v1", "stage": "final",
        "source_ref": reference, "production_ref": reference,
        "source_identity": dict(identity, expected_source_fingerprint=args.expected_source_fingerprint,
                                approved_combined_source_ref=reference),
        "registry_sha256": sha(REGISTRY.read_bytes()),
        "ids_sha256": sha("\n".join(sorted(originals)).encode()),
        "measurement": "Actual paired warmed Gungraun named-region Ir; no subtraction",
        "adapter_sha256": sha(Path(__file__).read_bytes()),
        "inputs": recipes, "cells": rows,
    }
    if args.resume:
        previous = load(args.output)
        for field in ("source_identity", "registry_sha256", "ids_sha256"):
            if previous.get(field) != report[field]:
                raise ValueError(f"cannot resume changed {field}")
        validate_report(previous, reference)
        if previous.get("adapter_sha256") != report["adapter_sha256"]:
            if not args.extend_adapters:
                raise ValueError("cannot resume changed adapter without --extend-adapters")
            previous.setdefault("previous_adapter_sha256", []).append(previous["adapter_sha256"])
            previous["adapter_sha256"] = report["adapter_sha256"]
        restore_actual_region_counters(previous)
        report = previous
    checkpoint(args, report)
    if not args.plan_only:
        run_regimes(report["cells"], originals, args, report)
    validate_report(report, reference)
    checkpoint(args, report)
    print(json.dumps(report["summary"], sort_keys=True))


if __name__ == "__main__":
    main()
