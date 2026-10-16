"""Original stress Gungraun wrappers, including the full 2048-member LiteralSet."""

import argparse
from collections import Counter
import importlib.util
import json
import os
from pathlib import Path
import re
import subprocess
import sys

from family_replay import ROOT, load, save, sha

PACKAGE = ROOT / "tools/stress-warmed"
SPEC = importlib.util.spec_from_file_location("original_stress_run", PACKAGE / "run.py")
DRIVER = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(DRIVER)


def stress_index(original):
    if (original["family"] != "stress_gungraun"
            or original.get("grain") != "native_engine_record"
            or original["operation"] != "count"):
        return None
    descriptor = original["native_descriptor"]["gungraun_id"]
    if descriptor == "large_literal_set":
        index = 29
    else:
        match = re.fullmatch(r"cases_(\d+)", descriptor)
        if match is None:
            raise ValueError("original stress descriptor differs")
        index = int(match[1])
    if not 0 <= index <= 29:
        raise ValueError("original stress index outside the source table")
    return index


def stress_result(directory, original, args, index):
    measured = load(directory / "measurement.json")
    target = Path(measured["source_identity"]["environment"]["CARGO_TARGET_DIR"]).resolve()
    if not target.is_relative_to(ROOT / "target"):
        raise ValueError("original stress build target must remain inside checkout target/")
    env = args.env.copy()
    env.update(CARGO_TARGET_DIR=str(target), CARGO_BUILD_JOBS="1", RUSTC_WRAPPER="",
               CARGO_PROFILE_RELEASE_DEBUG="0", CARGO_PROFILE_RELEASE_BUILD_OVERRIDE_DEBUG="0",
               REGEXITY_MUTANTS="1", REGEXITY_ORIGINAL_STRESS_INDEX=str(index))
    guard = DRIVER.frozen_guard(args, env)
    guard.resume(measured["source_identity"])
    if measured["source_unchanged"] is not True:
        raise ValueError("original stress collection lacks frozen source attestation")
    for path, record in original["native_recipe"]["sources"].items():
        if sha((ROOT / path).read_bytes()) != record["sha256"]:
            raise ValueError(f"original canonical stress source changed: {path}")
    parity = measured["parity"]
    key = original["native_key"].split("/")
    allowed = ({"regexity_literal_set", "regex_crate_literal_set"} if index == 29
               else {"bench_regexity", "bench_regex_crate"})
    if (len(key) != 4 or key[0] != "stress_gungraun"
            or key[1] != f"stress_gungraun::stress::{key[2]}"
            or key[2] not in allowed or key[3] != parity["name"]
            or parity["index"] != index or parity["pattern"] != original["pattern"]
            or parity["input_sha256"] != original["input_sha256"]
            or parity["input_bytes"] != original["input_bytes"]
            or parity["iterations"] != original["iterations"]
            or parity["case_insensitive"] is not False or parity["unicode"] is not True
            or parity["regexity"] != parity["expected"]
            or parity["reference"] != parity["expected"]):
        raise ValueError("original stress source/input/options/repetitions/oracle contract differs")
    for engine in ("regexity", "reference"):
        if DRIVER.read_parity(directory / f"{engine}.log") != parity:
            raise ValueError("original stress native oracle log differs")
    artifact, profiles = measured["artifact"], measured["profiles"]
    guard.verify_binary(artifact, measured["recipe"])
    if (set(profiles) != {"regexity", "reference"}
            or any(profile["Ir"] <= 0 for profile in profiles.values())):
        raise ValueError("original stress requires both actual positive region counters")
    guard.verify_profiles(profiles, artifact)
    for engine in profiles:
        if measured["commands"][engine][:2] != [
                str(ROOT / artifact["path"]), DRIVER.selection(index, engine)]:
            raise ValueError("original stress named-region selector differs")
    ours, other = profiles["regexity"]["Ir"], profiles["reference"]["Ir"]
    return {
        "status": "measured", "parity": "matched", "parity_evidence": parity,
        "final_regexity_ir": ours, "current_regex_ir": other, "final_reference_ir": other,
        "final_raw_profiles": profiles,
        "comparison": "win" if ours < other else "loss" if ours > other else "tie",
        "provenance": {
            "production_ref": args.production_ref,
            "production_fingerprint": args.expected_source_fingerprint,
            "source_sha256": guard.identity["source_sha256"],
            "tools": guard.identity["tools"], "environment": guard.identity["environment"],
            "executables": {"paired": artifact["sha256"]}, "executable": artifact,
            "executable_mode": "0o555", "private_directory_mode": "0o700",
            "compile_options": {"case_insensitive": False, "unicode": True,
                                "iterations": parity["iterations"],
                                "original_functions": measured["recipe"]["functions"]},
            "input_sha256": parity["input_sha256"], "measurement": measured["measurement"],
            "original_recipe": measured["recipe"], "commands": measured["commands"],
        },
    }


def run_stress(cells, originals, args, report):
    report["original_stress_adapter_sha256"] = sha(Path(__file__).read_bytes())
    for row in cells:
        if row["status"] in ("measured", "blocked_source_exclusion_not_approved"):
            continue
        original = originals[row["id"]]
        index = stress_index(original)
        if index is None:
            continue
        directory = args.work / "original-stress" / f"{index:02}"
        directory.mkdir(parents=True, exist_ok=True)
        output = directory / "measurement"
        invocation = [
            sys.executable, str(PACKAGE / "run.py"), "--case-index", str(index),
            "--stage", "final", "--production-ref", args.production_ref,
            "--approved-combined-source-ref", args.production_ref,
            "--expected-source-fingerprint", args.expected_source_fingerprint,
            "--output", str(output), "--target-dir", str(args.target_dir),
        ]
        row["attempts"] = [{"adapter": "original-stress-source-table", "case_index": index,
                            "native_proof_sha256": row["native_proof_sha256"]}]
        save(args.output, report)
        if not (output / "measurement.json").exists():
            log = directory / "driver.log"
            with log.open("w") as stream:
                process = subprocess.run(invocation, cwd=ROOT, env=args.env, stdout=stream,
                                         stderr=subprocess.STDOUT, check=False)
            if process.returncode:
                diagnostic = log.read_text()
                row.update(
                    status="compile_failure" if "NativeBuildFailure" in diagnostic
                    else "collection_failure",
                    reason=f"original stress source adapter exited {process.returncode}",
                    diagnostic_sha256=sha(log.read_bytes()),
                )
                save(args.output, report)
                continue
        row.update(stress_result(output, original, args, index))
        row.pop("reason", None)
        report["source_unchanged"] = True
        save(args.output, report)


def main():
    from current_native_adapter import compact_contexts, proof
    from current_snapshot import compact_cell, production_identity, validate_report

    parser = argparse.ArgumentParser(description=__doc__)
    DRIVER.add_stage_arguments(parser)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--work", type=Path, required=True)
    parser.add_argument("--target-dir", type=Path, required=True)
    parser.add_argument("--resume", action="store_true")
    args = parser.parse_args()
    reference = DRIVER.configure_stage(parser, args)
    if reference is None:
        return
    if args.stage != "final":
        parser.error("current original stress collection requires approved --stage final")
    args.production_ref = reference
    for name in ("output", "work", "target_dir"):
        path = getattr(args, name).resolve()
        if not path.is_relative_to(ROOT):
            parser.error("all outputs and targets must remain within this checkout")
        setattr(args, name, path)
    registry_path = ROOT / "benches/performance_runs/canonical_registry.json.gz"
    originals = {row["id"]: row for row in load(registry_path)["cells"]
                 if row["family"] == "stress_gungraun"}
    if len(originals) != 60 or {stress_index(row) for row in originals.values()} != set(range(30)):
        raise ValueError("original stress membership no longer matches the source table")
    inputs, rows = {}, []
    for original in originals.values():
        row = compact_cell(original, {}, inputs, {})
        native_proof = proof(original)
        row.update(native_proof=native_proof,
                   native_proof_sha256=sha(json.dumps(native_proof, sort_keys=True).encode()))
        rows.append(row)
    report = {
        "schema": "regexity-cell-results-v1", "stage": "final",
        "source_ref": reference, "production_ref": reference,
        "registry_sha256": sha(registry_path.read_bytes()),
        "ids_sha256": sha("\n".join(sorted(originals)).encode()),
        "measurement": "actual warmed Gungraun named-region Ir; no subtraction",
        "source_identity": dict(
            production_identity(reference),
            expected_source_fingerprint=args.expected_source_fingerprint,
            approved_combined_source_ref=reference,
        ),
        "inputs": inputs, "cells": rows,
        "original_stress_adapter_sha256": sha(Path(__file__).read_bytes()),
    }
    if args.resume:
        previous = load(args.output)
        for field in ("ids_sha256", "source_identity", "registry_sha256",
                      "original_stress_adapter_sha256"):
            if previous.get(field) != report[field]:
                raise ValueError(f"cannot resume changed original stress {field}")
        validate_report(previous, reference)
        report, rows = previous, previous["cells"]
    args.env = os.environ.copy()
    args.env.update(CARGO_BUILD_JOBS="1", RUSTC_WRAPPER="", REGEXITY_MUTANTS="1",
                    CARGO_PROFILE_RELEASE_DEBUG="0", CARGO_PROFILE_RELEASE_BUILD_OVERRIDE_DEBUG="0")
    args.work.mkdir(parents=True, exist_ok=True)
    args.target_dir.mkdir(parents=True, exist_ok=True)
    save(args.output, report)
    run_stress(rows, originals, args, report)
    compact_contexts(report)
    report["summary"] = {
        "canonical_cells": len(rows), "statuses": dict(Counter(row["status"] for row in rows)),
        "comparisons": dict(Counter(row["comparison"] for row in rows if row.get("comparison"))),
    }
    validate_report(report, reference)
    save(args.output, report)
    print(json.dumps(report["summary"], sort_keys=True))


if __name__ == "__main__":
    main()
