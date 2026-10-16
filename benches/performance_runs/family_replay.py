#!/usr/bin/env python3
"""Sharded, resource-bounded actual Gungraun replay of explicit inventory cells.

Inputs and results are self-contained: no historical checkout or private report
is consulted. Setup, compilation and both warm calls remain in focused::setup,
outside both Gungraun named measurement regions. Ir is never subtracted.
"""

import argparse
import base64
from collections import defaultdict
import gzip
import hashlib
import io
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import zlib


ROOT = Path(__file__).resolve().parents[2]
OPERATIONS = ("is_match", "find", "captures", "count")


def sha(data):
    return hashlib.sha256(data).hexdigest()


def pattern_key(cell):
    return (cell.get("pattern"), cell.get("dialect", "Rust"),
            cell.get("force_backend"), cell.get("force_operation"))


def materialize(recipe):
    kind = recipe["kind"]
    if kind == "text":
        return recipe["text"].encode("utf-8")
    if kind == "hex":
        return bytes.fromhex(recipe["hex"])
    if kind == "zlib":
        return zlib.decompress(base64.b64decode(recipe["base64"], validate=True))
    if kind == "gzip-base64":
        return gzip.decompress(base64.b64decode(recipe["base64"], validate=True))
    if kind == "repeat":
        count = recipe["count"]
        if not isinstance(count, int) or count < 0:
            raise ValueError("repeat count must be a nonnegative integer")
        return materialize(recipe["value"]) * count
    if kind == "concat":
        return b"".join(materialize(part) for part in recipe["parts"])
    if kind == "utf8_lossy":
        return materialize(recipe["value"]).decode("utf-8", errors="replace").encode("utf-8")
    if kind == "lines":
        start, end = recipe.get("start"), recipe.get("end")
        if any(value is not None and (not isinstance(value, int) or value < 0)
               for value in (start, end)):
            raise ValueError("line bounds must be nonnegative integers")
        parts = materialize(recipe["value"]).split(b"\n")
        lines = [part + b"\n" for part in parts[:-1]]
        if parts[-1]:
            lines.append(parts[-1])
        return b"".join(lines[start:end])
    if kind == "format_lines":
        count = recipe["count"]
        every = recipe.get("every")
        if not isinstance(count, int) or count < 0:
            raise ValueError("format_lines count must be a nonnegative integer")
        if every is not None and (not isinstance(every, int) or every < 1):
            raise ValueError("format_lines every must be a positive integer")
        return b"".join(
            (recipe["alternate"] if every is not None and index % every == 0
             else recipe["format"]).format(i=index).encode("utf-8")
            for index in range(count)
        )
    if kind in ("file", "gzip-file"):
        path = (ROOT / recipe["path"]).resolve()
        if not path.is_relative_to(ROOT):
            raise ValueError("input file must be inside repository")
        data = path.read_bytes()
        if kind == "gzip-file":
            if sha(data) != recipe["compressed_sha256"]:
                raise ValueError(f"compressed input hash differs: {recipe['path']}")
            data = gzip.decompress(data)
            if (sha(data) != recipe["uncompressed_sha256"]
                    or len(data) != recipe["uncompressed_bytes"]):
                raise ValueError(f"decompressed input differs: {recipe['path']}")
            return data
        if sha(data) != recipe["sha256"]:
            raise ValueError(f"input file hash differs: {recipe['path']}")
        return data
    raise ValueError(f"unknown input recipe kind: {kind}")


def save(path, report):
    path.parent.mkdir(parents=True, exist_ok=True)
    temporary = path.with_name(path.name + ".tmp")
    with temporary.open("wb") as raw:
        if path.suffix == ".gz":
            with gzip.GzipFile(filename="", mode="wb", fileobj=raw, mtime=0) as compressed:
                with io.TextIOWrapper(compressed, encoding="ascii", newline="\n") as output:
                    json.dump(report, output, separators=(",", ":"), ensure_ascii=True)
                    output.write("\n")
        else:
            with io.TextIOWrapper(raw, encoding="ascii", newline="\n") as output:
                json.dump(report, output, separators=(",", ":"), ensure_ascii=True)
                output.write("\n")
    temporary.replace(path)


def load(path):
    with path.open("rb") as raw:
        compressed = raw.read(2) == b"\x1f\x8b"
    opener = gzip.open if compressed else open
    with opener(path, "rt", encoding="utf-8") as source:
        return json.load(source)


def compact_result(directory, operation):
    metadata = json.loads((directory / "provenance.json").read_text())
    records = json.loads((directory / "instructions.json").read_text())
    pair = {}
    profiles = {}
    for engine in ("regexity", "reference"):
        matches = [record for record in records
                   if f"/{engine}.{operation}/" in "/" + record["profile"]]
        if len(matches) != 1:
            raise ValueError(f"expected one {engine}.{operation} profile, found {len(matches)}")
        record = matches[0]
        pair[engine] = record["Ir"]
        profiles[engine] = sha((directory / "gungraun" / record["profile"]).read_bytes())
    if metadata.get("operation_exit_codes", {}).get(operation, metadata["exit_code"]) != 0:
        raise ValueError(f"{operation} failed; see {directory.relative_to(ROOT)}/run.log")
    if not metadata["source_unchanged"]:
        raise ValueError("measurement failed or sources changed")
    artifact = metadata.get("artifact", {})
    guards = metadata.get("executable_guards", [])
    if (artifact.get("schema") != "focused-private-elf-v1"
            or metadata.get("executable_unchanged") is not True
            or metadata.get("profile_executable_verified") is not True
            or len(guards) < 2
            or any(not guard["valid"] or guard["sha256"] != artifact["sha256"]
                   for guard in guards)):
        raise ValueError("invalid executable provenance: immutable identity guards absent/failed; requires replay")
    log = (directory / "run.log").read_text()
    label = {"is_match": "IsMatch", "find": "Find", "captures": "Captures", "count": "Count"}[operation]
    parity = [line.strip() for line in log.splitlines()
              if f"FOCUSED_PARITY {label} " in line]
    if not parity or "FOCUSED_SPANS " not in log:
        raise ValueError("successful named-region collection lacks public-answer/ordered-span parity")
    provenance = {
        key: metadata[key] for key in (
            "matcher_commit", "rustc", "cargo", "valgrind", "gungraun_runner",
            "engine_versions", "lock_sha256", "measurement",
        )
    }
    provenance.update(
        source_sha256=sha(json.dumps(metadata["source_sha256"], sort_keys=True).encode()),
        profile_sha256=profiles,
        executables=metadata.get("executables", {}),
        input_sha256=metadata["input_sha256"],
        compile_options=metadata.get("compile_options"),
        baseline_matcher_commit=metadata.get("baseline_matcher_commit"),
        baseline_production_identical_to_pin=metadata.get("baseline_production_identical_to_pin"),
        executable_identity={
            "schema": artifact["schema"], "path": artifact["path"],
            "sha256": artifact["sha256"],
            "build_identity_sha256": artifact["build_identity_sha256"],
            "generated_source_sha256": artifact["generated_source_sha256"],
            "guards": guards, "profile_command_verified": True,
        },
    )
    return pair, list(dict.fromkeys(parity)), provenance


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--manifest", type=Path, required=True)
    parser.add_argument("--family", action="append")
    parser.add_argument("--shard-index", type=int, default=0)
    parser.add_argument("--shard-count", type=int, default=1)
    sys.path.insert(0, str(ROOT / "tools"))
    from native_source import (
        PRODUCTION, add_stage_arguments, configure_stage,
        production_fingerprint, require_committed_source,
    )
    add_stage_arguments(parser)
    parser.set_defaults(stage="candidate")
    parser.add_argument("--generate-only", action="store_true")
    parser.add_argument("--work", type=Path, required=True)
    parser.add_argument("--target-dir", type=Path, default=ROOT / "target/family-replay-build")
    parser.add_argument("--max-input-bytes", type=int, default=1048576)
    parser.add_argument("--timeout-seconds", type=int, default=1800)
    args = parser.parse_args(argv)
    reference = None
    if not args.generate_only or args.print_source_fingerprint:
        reference = configure_stage(parser, args)
        if args.print_source_fingerprint:
            return 0
    if args.shard_count < 1 or not 0 <= args.shard_index < args.shard_count:
        parser.error("require 0 <= shard-index < shard-count")
    if args.max_input_bytes < 0 or args.timeout_seconds < 1:
        parser.error("invalid resource limits")
    for path in (args.work, args.target_dir, args.manifest):
        if not path.resolve().is_relative_to(ROOT):
            parser.error("manifest, work and target-dir must be inside repository")
    args.work = args.work.resolve()
    if args.work.exists():
        parser.error("work must be a fresh directory")
    manifest = load(args.manifest)
    cells = manifest["cells"]
    ids = [cell["id"] for cell in cells]
    if len(ids) != len(set(ids)):
        parser.error("manifest has duplicate cell IDs")
    selected = [dict(cell) for cell in cells
                if (not args.family or cell["family"] in args.family)
                and int(sha(cell["id"].encode()), 16) % args.shard_count == args.shard_index]
    source_paths = set()
    for relative in PRODUCTION:
        path = ROOT / relative
        if path.is_dir():
            source_paths.update(p for p in path.rglob("*") if p.is_file())
        elif path.is_file():
            source_paths.add(path)
    identity = {
        "production_ref": reference,
        "production_fingerprint": production_fingerprint(),
        "expected_source_fingerprint": args.expected_source_fingerprint,
        "fingerprint_algorithm": "pike_native.production_fingerprint-v1",
        "approved_combined_source_ref": args.approved_combined_source_ref,
        "source_sha256": {str(path.relative_to(ROOT)): sha(path.read_bytes())
                         for path in sorted(source_paths)},
    }
    drivers = (Path(__file__), ROOT / "tools/native_source.py",
               ROOT / "benches/performance_runs/pike_native.py",
               ROOT / "tools/focused-instructions/run.py")
    driver_hashes = {str(path.relative_to(ROOT)): sha(path.read_bytes()) for path in drivers}

    def assert_frozen():
        if reference is not None:
            require_committed_source(reference)
        if production_fingerprint() != identity["production_fingerprint"]:
            raise RuntimeError("focused production source changed during collection")
        if {str(path.relative_to(ROOT)): sha(path.read_bytes()) for path in drivers} != driver_hashes:
            raise RuntimeError("focused replay controller changed during collection")

    for cell in selected:
        if args.stage != "baseline":
            cell["final_regexity_ir"] = None
        if args.stage == "candidate":
            cell["family_candidate_regexity_ir"] = None
    args.work.mkdir(parents=True)
    report = {
        "schema": "regexity-cell-results-v1",
        "inventory_sha256": sha(args.manifest.read_bytes()),
        "stage": args.stage, "shard_index": args.shard_index, "shard_count": args.shard_count,
        "measurement": "actual warmed Gungraun named-region Ir; no subtraction",
        "baseline_matcher_commit": "1f46101dcaaa9fbea8a93d346768ffc6838b0c8c",
        "inputs": manifest.get("inputs", {}),
        "cells": selected,
        "source_identity": identity, "driver_sha256": driver_hashes,
    }
    output = args.work / "results.json"
    env = os.environ.copy()
    env.update(REGEXITY_MUTANTS="1", CARGO_BUILD_JOBS="1", RUSTC_WRAPPER="")
    groups = defaultdict(list)
    for cell in selected:
        groups[pattern_key(cell)].append(cell)
    compiled_artifacts = {}
    measurements = {}
    for index, cell in enumerate(cell for group in groups.values() for cell in group):
        assert_frozen()
        if cell.get("input_recipe") is None and cell.get("input_recipe_ref") is not None:
            cell["input_recipe"] = report["inputs"][cell["input_recipe_ref"]]
        for key in ("baseline_regexity_ir", "current_regex_ir", "final_regexity_ir"):
            cell.setdefault(key, None)
        operation = cell["operation"].replace("-", "_")
        cell["operation"] = operation
        cell.setdefault("parity", "not_run")
        if (operation not in OPERATIONS or cell.get("dialect", "Rust") != "Rust"
                or cell.get("bytes") or cell.get("matcher") == "LiteralSet"
                or cell.get("grain") == "native_engine_record" or cell.get("native_contract")
                or cell.get("native_handler")):
            cell.update(status="unsupported",
                        reason="focused replay supports UTF-8 Rust matchers and four public operations; native sets/bytes require their source adapter")
            save(output, report)
            continue
        if not cell.get("input_recipe"):
            cell.update(status="missing_recipe", reason="inventory source has no materialized input recipe")
            save(output, report)
            continue
        if cell.get("input_bytes", 0) > args.max_input_bytes:
            cell.update(status="large_deferred", reason="explicit max-input-bytes resource limit")
            save(output, report)
            continue
        try:
            data = materialize(cell["input_recipe"])
            data.decode("utf-8")
            if len(data) > args.max_input_bytes:
                raise ValueError("materialized input exceeds max-input-bytes")
            if cell.get("input_sha256") not in (None, sha(data)):
                raise ValueError("input SHA256 differs from inventory")
            if cell.get("input_bytes") not in (None, len(data)):
                raise ValueError("input length differs from inventory")
        except (OSError, ValueError) as error:
            cell.update(status="input_failure", reason=str(error))
            save(output, report)
            continue
        cell.update(input_sha256=sha(data), input_bytes=len(data))
        key = pattern_key(cell)
        measurement_key = (key, sha(data), cell.get("iterations", 1))
        if measurement_key in measurements and not args.generate_only:
            measurement, failure = measurements[measurement_key]
            if failure:
                cell.update(failure)
            else:
                try:
                    collect(cell, measurement, args.stage, identity)
                except (OSError, ValueError) as error:
                    cell.update(status="collection_failure", reason=str(error))
            save(output, report)
            continue
        directory = args.work / f"{index:06d}"
        directory.mkdir()
        haystack = directory / "haystack.txt"
        haystack.write_bytes(data)
        if args.generate_only:
            cell["status"] = "generated"
            save(output, report)
            continue
        measurement = directory / "measurement"
        operations = sorted({
            other["operation"].replace("-", "_") for other in groups[key]
            if (other.get("input_sha256") == cell["input_sha256"]
                or other.get("input_recipe_ref") == cell.get("input_recipe_ref") is not None
                or other.get("input_recipe") == cell["input_recipe"])
            and other.get("iterations", 1) == cell.get("iterations", 1)
            and other["operation"].replace("-", "_") in OPERATIONS
        } | {operation})
        invocation = [
            sys.executable, str(ROOT / "tools/focused-instructions/run.py"),
            "--pattern", cell["pattern"], "--haystack", str(haystack),
            "--regime", cell["regime"], "--output", str(measurement),
            "--iterations", str(cell.get("iterations", 1)),
            "--target-dir", str(args.target_dir.resolve()), "--operations", *operations,
        ]
        for option in ("force_backend", "force_operation"):
            if cell.get(option):
                invocation.extend(["--" + option.replace("_", "-"), cell[option]])
        if key in compiled_artifacts:
            invocation.extend(["--compiled-artifact", str(compiled_artifacts[key])])
        try:
            with (directory / "driver.log").open("w") as log:
                with subprocess.Popen(invocation, cwd=ROOT, env=env, stdout=log,
                                      stderr=subprocess.STDOUT, start_new_session=True) as process:
                    try:
                        returncode = process.wait(timeout=args.timeout_seconds)
                    except subprocess.TimeoutExpired:
                        os.killpg(process.pid, signal.SIGKILL)
                        process.wait()
                        raise
            assert_frozen()
            if (measurement / "provenance.json").exists() and (
                    measurement / "instructions.json").exists():
                collect(cell, measurement, args.stage, identity)
            elif returncode:
                log = (directory / "driver.log").read_text()
                cell.update(
                    status="semantic_failure" if "assertion" in log else "compile_or_tool_failure",
                    reason=f"focused runner exit {returncode}; see {directory.relative_to(ROOT)}/driver.log",
                    diagnostic_tail=log[-2000:],
                )
            else:
                raise ValueError("runner returned success without measurement files")
            artifact = measurement / "artifact.json"
            if artifact.exists():
                compiled_artifacts[key] = artifact
        except subprocess.TimeoutExpired:
            cell.update(status="resource_timeout", reason="watchdog limit; not timing evidence")
        except (OSError, ValueError) as error:
            cell.update(status="collection_failure", reason=str(error))
        has_profiles = (measurement / "instructions.json").exists()
        failure = ({key: cell[key] for key in ("status", "reason", "diagnostic_tail")
                    if key in cell} if not has_profiles else None)
        measurements[measurement_key] = (measurement, failure)
        assert_frozen()
        report["source_unchanged"] = True
        save(output, report)
    save(output, report)
    print(f"{len(selected)} explicit cells: {output}")
    return 0


def collect(cell, measurement, stage, source_identity=None):
    if stage == "final" and (
            source_identity is None or source_identity.get("production_ref") is None
            or source_identity.get("approved_combined_source_ref") != source_identity["production_ref"]):
        raise ValueError("final counters require an explicitly approved combined production source")
    pair, parity, provenance = compact_result(measurement, cell["operation"])
    if stage == "baseline":
        if provenance.get("baseline_production_identical_to_pin") is not True:
            raise ValueError("baseline measurement production sources differ from the required pin")
        cell["baseline_production_identical_to_pin"] = True
    metric = ("baseline_regexity_ir" if stage == "baseline" else
              "family_candidate_regexity_ir" if stage == "candidate" else "final_regexity_ir")
    cell[metric] = pair["regexity"]
    if stage == "baseline":
        cell["current_regex_ir"] = pair["reference"]
    else:
        prefix = "family_candidate" if stage == "candidate" else "final"
        cell[f"{prefix}_reference_ir"] = pair["reference"]
        cell[f"{prefix}_provenance"] = provenance
        if stage == "candidate":
            cell["family_candidate_measurement"] = {
                "regexity_ir": pair["regexity"], "reference_ir": pair["reference"],
                "provenance": provenance, "parity": "matched", "status": "measured",
            }
    cell.update(status="measured", parity="matched", parity_evidence=parity,
                provenance=provenance)
    if stage == "baseline":
        cell["baseline_provenance"] = provenance
    else:
        cell["reference_comparison"] = (
            "loss" if pair["regexity"] > pair["reference"] else
            "win" if pair["regexity"] < pair["reference"] else "tie")


if __name__ == "__main__":
    sys.exit(main())
