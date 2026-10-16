#!/usr/bin/env python3
"""Collect an exact current noncorpus partition without changing native contracts."""

import argparse
from collections import Counter, defaultdict
import json
import os
from pathlib import Path
import subprocess
import sys

from current_snapshot import (
    CONTRACT_FIELDS, compact_cell, partition_cells, production_identity, validate_report,
)
from family_replay import ROOT, load, materialize, save, sha

sys.path.insert(0, str(ROOT / "tools"))
from native_source import (
    NativeBuildFailure, NativeProfileFailure, add_stage_arguments,
    configure_stage, require_committed_source,
)


HERE = Path(__file__).resolve().parent
REGISTRY = HERE / "canonical_registry.json.gz"
OPERATIONS = {"count", "captures", "find", "is_match"}
EXTRA_CONTRACT_FIELDS = (
    "bytes", "cohort", "size", "mode", "member", "mutation", "matcher",
    "native_handler", "native_descriptor", "source_family", "scope", "model",
    "case_insensitive", "unicode", "contract", "source_input_recipe",
)


def proof(cell):
    """Retain the original operation declaration, not a replacement fixture."""
    fields = set(CONTRACT_FIELDS + EXTRA_CONTRACT_FIELDS) | {
        "native_iterations", "source_sha256", "source_cell", "native_operations",
    }
    return {key: cell[key] for key in sorted(fields) if key in cell}


def focused_contract(cell):
    operation = cell["operation"]
    if operation not in OPERATIONS:
        return None, "original operation is not one of the four focused public APIs"
    if cell.get("grain") != "operation_cell":
        return None, "native wrapper requires its original source adapter"
    if cell.get("dialect", "Rust") != "Rust":
        return None, "focused matcher does not implement the original dialect"
    if (cell.get("bytes") is True or cell.get("flags") or cell.get("macro_flags")
            or cell.get("native_contract") or cell.get("native_handler")
            or cell.get("source_options") or cell.get("matcher")):
        return None, "native options or result consumption require a source-specific adapter"
    if not isinstance(cell.get("pattern"), str):
        return None, "original pattern is not a single regular expression"
    iterations = cell.get("iterations")
    if iterations is None:
        return None, "original iteration count is not explicitly declared"
    if not isinstance(iterations, int) or isinstance(iterations, bool) or iterations < 1:
        raise ValueError("invalid original iteration count")
    return {
        "operation": operation, "pattern": cell["pattern"], "iterations": iterations,
        "force_backend": cell.get("force_backend"),
        "force_operation": cell.get("force_operation"),
        "source_contract": "",
    }, None


def input_bytes(cell, registry):
    recipe = cell.get("input_recipe")
    if recipe is None:
        recipe = registry["inputs"].get(cell.get("input_recipe_ref"))
    if recipe is None:
        raise ValueError("canonical cell has no original input recipe")
    data = materialize(recipe)
    if sha(data) != cell.get("input_sha256") or len(data) != cell.get("input_bytes"):
        raise ValueError("materialized original input hash or length differs")
    data.decode("utf-8")
    return data, recipe


def focused_result(directory, operation, contract, identity):
    metadata = load(directory / "provenance.json")
    artifact = metadata["artifact"]
    records = load(directory / "instructions.json")
    if (metadata["production_ref"] != identity["production_ref"]
            or metadata["production_fingerprint"] != identity["production_fingerprint"]
            or metadata["iterations"] != contract["iterations"]
            or metadata["pattern"] != contract["pattern"]
            or metadata["compile_options"] != {
                "dialect": "Rust", "force_backend": contract["force_backend"],
                "force_operation": contract["force_operation"],
                "source_contract": contract["source_contract"],
            }):
        raise ValueError("focused collection differs from the original source contract")
    guards = metadata.get("executable_guards", [])
    if (artifact.get("schema") != "focused-private-elf-v2"
            or metadata.get("source_unchanged") is not True
            or metadata.get("executable_unchanged") is not True
            or metadata.get("profile_executable_verified") is not True
            or len(guards) < 2
            or any(not guard["valid"] or guard["sha256"] != artifact["sha256"]
                   for guard in guards)):
        raise ValueError("paired collection lacks immutable executable/source guards")
    if metadata["operation_exit_codes"].get(operation) != 0:
        raise ValueError("original operation failed during paired collection")
    profiles = {}
    for engine in ("regexity", "reference"):
        matching = [record for record in records
                    if f"/{engine}.{operation}/" in "/" + record["profile"]]
        if len(matching) != 1:
            raise ValueError(f"expected exactly one named {engine}.{operation} region")
        record = matching[0]
        raw = (directory / "gungraun" / record["profile"]).read_bytes()
        if sha(raw) != record["sha256"]:
            raise ValueError("profile body changed after collection")
        profiles[engine] = record
    log = (directory / "run.log").read_text()
    label = {"count": "Count", "captures": "Captures", "find": "Find",
             "is_match": "IsMatch"}[operation]
    parity = sorted(set(line.strip() for line in log.splitlines()
                        if f"FOCUSED_PARITY {label} " in line))
    if not parity or "FOCUSED_SPANS " not in log:
        raise ValueError("paired collection lacks operation and ordered-span oracle parity")
    provenance = {
        "production_ref": identity["production_ref"],
        "production_fingerprint": identity["production_fingerprint"],
        "executables": {"paired": artifact["sha256"]},
        "build_identity_sha256": artifact["build_identity_sha256"],
        "generated_source_sha256": artifact["generated_source_sha256"],
        "executable_mode": "0o555", "private_directory_mode": "0o700",
        "source_sha256": metadata["source_sha256"],
        "tools": artifact["build_identity"]["tools"],
        "versions": artifact["build_identity"]["versions"],
        "compile_options": metadata["compile_options"],
        "input_sha256": metadata["input_sha256"],
        "measurement": metadata["measurement"], "guards": guards,
    }
    return profiles, parity, provenance


def classify_failure(directory, returncode):
    if not directory.exists():
        return "tool_failure", f"runner exited {returncode} without measurement directory"
    build = directory / "build.log"
    run = directory / "run.log"
    text = build.read_text() if build.exists() else ""
    runtime = run.read_text() if run.exists() else ""
    if "error:" in text or "error[" in text:
        return "compile_failure", "original contract did not compile; build log SHA256=" + sha(text.encode())
    if "assertion" in runtime or "panicked at" in runtime:
        return "semantic_failure", "original operation failed runtime/oracle assertion; log SHA256=" + sha(runtime.encode())
    return "tool_failure", f"runner exited {returncode}; no valid paired named-region evidence"


def run_focused(cells, originals, registry, args, report):
    grouped = defaultdict(list)
    for row in cells:
        if row["status"] == "measured":
            continue
        original = originals[row["id"]]
        if (original["family"] == "features"
                or (original["family"] == "sherlock"
                    and original.get("grain") == "native_engine_record")):
            continue
        contract, reason = focused_contract(original)
        if contract is None:
            row.update(status="unmeasured", reason=reason)
            continue
        key = json.dumps(contract, sort_keys=True)
        grouped[key].append((row, original, contract))
    artifacts = {}
    for group in grouped.values():
        for row, original, contract in group:
            if row["status"] == "measured":
                continue
            require_committed_source(args.production_ref)
            directory = args.work / sha(row["id"].encode())
            directory.mkdir(parents=True, exist_ok=True)
            measurement = directory / "measurement"
            try:
                data, recipe = input_bytes(original, registry)
            except (ValueError, OSError) as error:
                row.update(status="collection_failure", reason=str(error))
                save(args.output, report)
                continue
            haystack = directory / "haystack.txt"
            haystack.write_bytes(data)
            build_key = tuple(contract[key] for key in
                              ("pattern", "force_backend", "force_operation", "source_contract"))
            invocation = [
                sys.executable, str(ROOT / "tools/focused-instructions/run.py"),
                "--production-ref", args.production_ref,
                "--expected-source-fingerprint", args.expected_source_fingerprint,
                "--pattern", contract["pattern"], "--haystack", str(haystack),
                "--regime", original.get("regime", original["id"]),
                "--iterations", str(contract["iterations"]), "--operations", contract["operation"],
                "--output", str(measurement), "--target-dir", str(args.target_dir),
            ]
            for option in ("force_backend", "force_operation"):
                if contract[option]:
                    invocation.extend(["--" + option.replace("_", "-"), contract[option]])
            if build_key in artifacts:
                invocation.extend(["--compiled-artifact", str(artifacts[build_key])])
            row["attempts"] = [{"adapter": "focused-original-public-api",
                                "native_proof_sha256": row["native_proof_sha256"]}]
            if not (measurement / "instructions.json").exists():
                with (directory / "driver.log").open("w") as log:
                    result = subprocess.run(invocation, cwd=ROOT, env=args.env,
                                            stdout=log, stderr=subprocess.STDOUT, check=False)
                if result.returncode:
                    status, reason = classify_failure(measurement, result.returncode)
                    row.update(status=status, reason=reason)
                    save(args.output, report)
                    continue
            try:
                profiles, parity, provenance = focused_result(
                    measurement, contract["operation"], contract, report["source_identity"])
            except (ValueError, OSError, KeyError) as error:
                row.update(status="collection_failure", reason=str(error))
                save(args.output, report)
                continue
            artifacts[build_key] = measurement / "artifact.json"
            ours, other = profiles["regexity"]["Ir"], profiles["reference"]["Ir"]
            row.update(status="measured", parity="matched", parity_evidence=parity,
                       final_regexity_ir=ours, current_regex_ir=other,
                       final_reference_ir=other, final_raw_profiles=profiles,
                       provenance=provenance,
                       comparison="win" if ours < other else "loss" if ours > other else "tie")
            row.pop("reason", None)
            report["source_unchanged"] = True
            save(args.output, report)


def run_batch(cells, originals, args, report):
    from current_native_batch import collect_batch

    for row in cells:
        original = originals[row["id"]]
        if (original["family"] != "batch_economics"
                or original["grain"] != "native_runtime_source_cell"
                or row["status"] == "measured"):
            continue
        row["attempts"] = [{"adapter": "original-batch-runtime",
                            "native_proof_sha256": row["native_proof_sha256"]}]
        try:
            result = collect_batch(
                original, args=args, reference=args.production_ref,
                work=args.work / "batch", target_dir=args.target_dir / "batch",
            )
        except NativeBuildFailure as error:
            row.update(status="compile_failure", reason=str(error))
        except NativeProfileFailure as error:
            row.update(status="runtime_failure", reason=str(error))
        except (ValueError, OSError) as error:
            row.update(status="collection_failure", reason=str(error))
        else:
            row.update(result)
            row["provenance"] = {
                "executables": {"paired": result["final_executable"]["sha256"]},
                "source_identity_sha256": sha(json.dumps(
                    result["source_identity"], sort_keys=True).encode()),
                "input_sha256": original["input_sha256"],
                "native_contract_proof": result["native_contract_proof"],
            }
            row["parity_evidence"] = result["final_parity_evidence"]
            ours, other = row["final_regexity_ir"], row["final_reference_ir"]
            row["comparison"] = "win" if ours < other else "loss" if ours > other else "tie"
            row.pop("reason", None)
        save(args.output, report)


def compact_contexts(report):
    contexts = report.setdefault("evidence_contexts", {})
    for row in report["cells"]:
        provenance = row.get("provenance", {})
        shared = {key: provenance.pop(key) for key in ("source_sha256", "tools", "versions")
                  if key in provenance}
        if shared:
            key = sha(json.dumps(shared, sort_keys=True).encode())
            contexts[key] = shared
            provenance["context_ref"] = key
        if "source_identity" in row:
            context = row.pop("source_identity")
            key = sha(json.dumps(context, sort_keys=True).encode())
            contexts[key] = context
            row["source_identity_ref"] = key
        if ("native_contract_proof" in row
                and row["native_contract_proof"] == provenance.get("native_contract_proof")):
            row.pop("native_contract_proof")


def recover_report(previous, planned, reference):
    """Retain independent compact proofs without rebinding their collector identity."""
    for field in ("ids_sha256", "source_identity", "registry_sha256", "partition_kind",
                  "partition_index", "partition_count", "inputs"):
        if previous.get(field) != planned[field]:
            raise ValueError(f"cannot recover changed {field}")
    validate_report(previous, reference)
    expected = {row["id"]: row for row in planned["cells"]}
    if (len(previous["cells"]) != len(expected)
            or {row["id"] for row in previous["cells"]} != set(expected)):
        raise ValueError("cannot recover changed or duplicate canonical membership")
    collector = {key: value for key, value in previous.items()
                 if key.endswith("adapter_sha256")}
    for row in previous["cells"]:
        original = expected[row["id"]]
        if (row.get("native_proof") != original["native_proof"]
                or row.get("native_proof_sha256") != original["native_proof_sha256"]):
            raise ValueError(f"cannot recover changed native contract: {row['id']}")
        if row["status"] != "unmeasured":
            row.setdefault("provenance", {}).setdefault("collector_identity", collector.copy())
    if previous.get("adapter_sha256") != planned["adapter_sha256"]:
        previous.setdefault("previous_adapter_sha256", []).append(previous["adapter_sha256"])
    previous["adapter_sha256"] = planned["adapter_sha256"]
    return previous


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    add_stage_arguments(parser)
    parser.add_argument("--partition-index", type=int, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--work", type=Path, required=True)
    parser.add_argument("--target-dir", type=Path, required=True)
    parser.add_argument("--plan-only", action="store_true")
    parser.add_argument("--resume", action="store_true")
    parser.add_argument("--recover-from", type=Path,
                        help="retain guarded independent proofs and schedule only pending cells")
    parser.add_argument("--extend-adapters", action="store_true",
                        help="retain validated same-pin evidence while adding committed adapters")
    args = parser.parse_args()
    reference = configure_stage(parser, args)
    if reference is None:
        return 0
    if args.stage != "final":
        parser.error("current native adapter requires explicitly approved --stage final")
    if args.extend_adapters and not args.resume:
        parser.error("--extend-adapters requires --resume")
    if args.recover_from and args.resume:
        parser.error("--recover-from and --resume are mutually exclusive")
    args.production_ref = reference
    for name in ("output", "work", "target_dir"):
        path = getattr(args, name).resolve()
        if not path.is_relative_to(ROOT):
            parser.error("all outputs and build targets must remain inside this checkout")
        setattr(args, name, path)
    identity = production_identity(reference)
    registry = load(REGISTRY)
    selected = partition_cells(registry["cells"], "native", args.partition_index)
    originals = {cell["id"]: cell for cell in selected}
    inputs = {}
    rows = []
    for original in selected:
        row = compact_cell(original, {}, inputs, {})
        row.update({key: original[key] for key in EXTRA_CONTRACT_FIELDS if key in original})
        native_proof = proof(original)
        row.update(native_proof=native_proof,
                   native_proof_sha256=sha(json.dumps(native_proof, sort_keys=True).encode()))
        rows.append(row)
    report = {
        "schema": "regexity-cell-results-v1", "stage": "final",
        "source_ref": reference, "production_ref": reference,
        "partition_kind": "native", "partition_index": args.partition_index, "partition_count": 8,
        "registry_sha256": sha(REGISTRY.read_bytes()),
        "ids_sha256": sha("\n".join(sorted(originals)).encode()),
        "measurement": "actual warmed Gungraun named-region Ir; no subtraction",
        "source_identity": dict(
            identity, expected_source_fingerprint=args.expected_source_fingerprint,
            approved_combined_source_ref=reference,
        ),
        "inputs": inputs, "cells": rows,
        "adapter_sha256": sha(Path(__file__).read_bytes()),
    }
    if args.recover_from:
        recovery = args.recover_from.resolve()
        if not recovery.is_relative_to(ROOT) or recovery == args.output:
            parser.error("--recover-from must be a distinct checkpoint inside this checkout")
        if args.output.exists():
            parser.error("recovery output already exists; use --resume")
        report = recover_report(load(recovery), report, reference)
        report.setdefault("recovery_sources", []).append({
            "path": str(recovery.relative_to(ROOT)),
            "sha256": sha(recovery.read_bytes()),
        })
        report["pending_only"] = True
        rows = report["cells"]
    if args.resume:
        previous = load(args.output)
        for field in ("ids_sha256", "source_identity", "registry_sha256"):
            if previous.get(field) != report[field]:
                raise ValueError(f"cannot resume changed {field}")
        if previous.get("adapter_sha256") != report["adapter_sha256"]:
            if not args.extend_adapters:
                raise ValueError("cannot resume changed adapter without --extend-adapters")
            previous = recover_report(previous, report, reference)
        report = previous
        rows = report["cells"]
    args.env = os.environ.copy()
    args.env.update(REGEXITY_MUTANTS="1", CARGO_BUILD_JOBS="1", RUSTC_WRAPPER="")
    args.work.mkdir(parents=True, exist_ok=True)
    args.target_dir.mkdir(parents=True, exist_ok=True)
    save(args.output, report)
    if not args.plan_only:
        matching = [row for row in rows if row["status"] not in (
            "not_applicable_matching_ir", "blocked_source_exclusion_not_approved",
        ) and (not report.get("pending_only") or row["status"] == "unmeasured")]

        def pending():
            return [row for row in matching
                    if not report.get("pending_only") or row["status"] == "unmeasured"]

        from current_native_features import run_features
        run_features(pending(), originals, args, report)
        from current_native_suites import run_suites
        run_suites(pending(), originals, args, report)
        from current_native_stress import run_stress
        run_stress(pending(), originals, args, report)
        from current_native_regimes import run_regimes
        run_regimes(pending(), originals, args, report)
        run_focused(pending(), originals, registry, args, report)
        run_batch(pending(), originals, args, report)
        from current_native_attribution import run_attribution
        run_attribution(pending(), originals, registry, args, report)
    compact_contexts(report)
    report["summary"] = {
        "canonical_cells": len(rows), "statuses": dict(Counter(row["status"] for row in rows)),
        "comparisons": dict(Counter(row["comparison"] for row in rows if row["comparison"])),
    }
    save(args.output, report)
    print(json.dumps(report["summary"], sort_keys=True))
    return 0


if __name__ == "__main__":
    sys.exit(main())
