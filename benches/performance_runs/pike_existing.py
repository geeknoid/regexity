#!/usr/bin/env python3
"""Replay all 68 transferred canonical Pike engine records with native operations."""

import argparse
import base64
from collections import Counter, defaultdict
import gzip
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tomllib
import zlib

from pike_native import (
    add_stage_arguments, commit_checkpoint, configure_stage, require_source, write_json as save,
    native_guard, native_invocation, native_profiles, verify_native_invocation,
)

ROOT = Path(__file__).resolve().parents[2]
BASELINE = "1f46101dcaaa9fbea8a93d346768ffc6838b0c8c"
OWNER = "01a142e0-7aad-716c-ae3f-3b7128615f7b"


def sha(data):
    return hashlib.sha256(data).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    add_stage_arguments(parser)
    parser.add_argument("--publish", type=Path)
    parser.add_argument("--commit-checkpoints", action="store_true")
    parser.add_argument("--work", type=Path, default=ROOT / "target/pike-existing-baseline")
    args = parser.parse_args()
    source_ref, fingerprint = configure_stage(parser, args)
    if args.print_source_fingerprint:
        print(fingerprint)
        return
    if args.publish:
        args.publish = args.publish.resolve()
        if not args.publish.is_relative_to(ROOT):
            parser.error("publish destination must be inside repository")
    if args.commit_checkpoints and not args.publish:
        parser.error("--commit-checkpoints requires --publish")
    work = args.work.resolve()
    if not work.is_relative_to(ROOT):
        parser.error("work must be inside repository")
    work.mkdir(parents=True, exist_ok=True)
    output = ROOT / "benches/performance_runs/pike_existing_baseline.json"
    inventory = json.loads(output.read_text())
    previous = inventory if args.candidate else None
    output = work / "measurements.json"
    cells = [dict(cell) for cell in inventory["cells"]]
    assert len(cells) == 68
    originals = {cell["id"]: cell for cell in previous["cells"]} if previous else {}
    groups = defaultdict(list)
    for cell in cells:
        parts = cell["native_key"].split("/")
        groups[(parts[0], "/".join(parts[1:-1]))].append(cell)
        cell.update(measurement_owner=OWNER, status="awaiting_native_collection",
                    operation="captures_checksum" if "tagged" in parts[1] else "is_match",
                    iterations=512 if parts[0] == "pike_attribution" else 1,
                    backend="forced_Nfa", final_regexity_ir=None,
                    baseline_regexity_ir=None, current_regex_ir=None, parity="not_run")
        for field in ("evidence", "answer", "family_candidate_ir", "baseline_engine_ir"):
            cell.pop(field, None)
        if previous is not None:
            cell.update(
                baseline_regexity_ir=originals[cell["id"]].get("baseline_regexity_ir"),
                baseline_current_regex_ir=originals[cell["id"]].get("current_regex_ir"),
                family_candidate_ir=None,
            )
    env = os.environ.copy()
    env.update(RUSTC_WRAPPER="", REGEXITY_MUTANTS="1", CARGO_BUILD_JOBS="1",
               CARGO_TARGET_DIR=str(ROOT / "target/pike-build"))
    guard = native_guard(args, source_ref, env)
    from native_source import NativeBuildFailure, writable_output
    writable_output(output)
    if args.publish:
        writable_output(args.publish)
    diff = subprocess.check_output(["git", "diff", BASELINE, "--",
                                    "crates/regexity/src", "crates/regexity_macros/src",
                                    "crates/regexity_macros_impl/src"], cwd=ROOT)
    assert args.candidate or not diff, "production must equal baseline"
    provenance = {
        "production_diff_sha256": sha(diff),
        "frozen_production_ref": source_ref,
        "source_fingerprint_sha256": fingerprint,
        "expected_source_fingerprint_sha256": args.expected_source_sha256,
        "approved_combined_source_ref": args.approved_combined_source_ref,
        "comparison_stage": args.stage,
        "head": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
        "rustc": subprocess.check_output(["rustc", "-vV"], text=True).strip(),
        "valgrind": subprocess.check_output(["valgrind", "--version"], text=True).strip(),
        "gungraun_runner": subprocess.check_output(["gungraun-runner", "--version"], text=True).strip(),
        "lock_sha256": sha((ROOT / "tools/pike-instructions/Cargo.lock").read_bytes()),
        "regex_version": next(package["version"] for package in tomllib.loads(
            (ROOT / "tools/pike-instructions/Cargo.lock").read_text())["package"]
                              if package["name"] == "regex"),
        "valgrind_archive_sha256": sha(
            (ROOT / "target/tools/valgrind-3.26.0.tar.bz2").read_bytes()),
        "rustflags": env.get("RUSTFLAGS", ""),
        "cargo_encoded_rustflags": env.get("CARGO_ENCODED_RUSTFLAGS", ""),
        "cargo_config_sha256": sha((ROOT / ".cargo/config.toml").read_bytes())
        if (ROOT / ".cargo/config.toml").exists() else None,
        "source_sha256": {
            str(p.relative_to(ROOT)): sha(p.read_bytes()) for p in [
                ROOT / "crates/regexity/benches/pike_attribution.rs",
                ROOT / "tools/pike-instructions/benches/attribution.rs",
                ROOT / "tools/pike-instructions/Cargo.toml",
            ] + [
                p for crate in ("regexity", "regexity_macros", "regexity_macros_impl")
                for p in (ROOT / "crates" / crate / "src").rglob("*") if p.is_file()
            ]
        },
    }
    identity = guard.identity
    identity_path = work / "resume-identity.json"
    if identity_path.exists():
        guard.resume(json.loads(identity_path.read_text()))
    elif any(work.glob("*/exit.json")):
        raise RuntimeError("existing work has no source/tool resume identity")
    else:
        save(identity_path, identity)
    report = {
        "schema": "regexity-native-existing-pike-v1", "required_baseline": BASELINE,
        "measurement": "actual warmed Gungraun named-region Ir; compilation/setup/lazy warm/drop excluded; no subtraction",
        "normalization": "none; retain raw 512-iteration attribution and single-call geometric totals",
        "comparison_stage": args.stage,
        "cells": cells, "provenance": provenance, "native_source_identity": guard.identity,
    }
    if not output.exists():
        save(output, report)
    try:
        binary, executable_record = guard.build(
            ["cargo", "bench", "--locked", "--manifest-path",
             str(ROOT / "tools/pike-instructions/Cargo.toml"),
             "--bench", "attribution", "--no-run"],
            env, work / "executables", "attribution",
            {"source_groups": [list(key) for key in sorted(groups)]})
    except NativeBuildFailure as error:
        build_log = work / "executables/attribution-build.log"
        for cell in cells:
            cell.update(status="compile_failure", reason=str(error),
                        diagnostic_sha256=sha(build_log.read_bytes()),
                        diagnostic_path=str(build_log.relative_to(ROOT)))
        save(output, report)
        if args.publish:
            save(args.publish, report)
            if args.commit_checkpoints:
                commit_checkpoint()
        return 1
    executable = str(binary)
    provenance["binary_sha256"] = executable_record["sha256"]
    provenance["benchmark_executable"] = executable_record["path"]
    report["executable_record"] = executable_record
    executable_identity = work / "executable-sha256.json"
    if executable_identity.exists():
        if json.loads(executable_identity.read_text()) != provenance["binary_sha256"]:
            raise RuntimeError("executable changed: cannot reuse previous profiles")
    else:
        save(executable_identity, provenance["binary_sha256"])
    for index, ((suite, name), group) in enumerate(sorted(groups.items())):
        guard.assert_frozen()
        directory = work / f"{index:03d}"
        directory.mkdir(exist_ok=True)
        home = directory / "gungraun"
        input_path = directory / "input.txt"
        env.update(PIKE_SUITE=suite, PIKE_CASE=name, PIKE_INPUT=str(input_path))
        expected_inputs = {cell.get("input_sha256") for cell in group}
        if len(expected_inputs) != 1 or None in expected_inputs:
            raise ValueError("original native source group lacks one exact input identity")
        expected_input = next(iter(expected_inputs))
        contract_path = directory / "native-contract.json"
        save(contract_path, {"suite": suite, "case": name, "input_sha256": expected_input})
        contract = {"path": str(contract_path), "sha256": sha(contract_path.read_bytes()),
                    "suite": suite, "case": name, "input_path": str(input_path),
                    "input_sha256": expected_input}
        if not (directory / "exit.json").exists():
            save(directory / "exit.json", native_invocation(
                guard, binary, executable_record, env, home,
                directory / "run.log", "*", contract))
        log = (directory / "run.log").read_text()
        attestation = json.loads((directory / "exit.json").read_text())
        verify_native_invocation(attestation, binary, executable_record, home, "*", contract)
        exit_code = attestation["exit_code"]
        if input_path.exists() and sha(input_path.read_bytes()) != expected_input:
            raise ValueError("native materialized input differs from its original source contract")
        parity = re.search(r"PIKE_PARITY actual=(\d+) expected=(\d+)", log)
        pattern = re.search(r"PIKE_PATTERN (.+)", log)
        records = {}
        raw_profiles = native_profiles(home)
        guard.verify_profiles({str(i): row for i, row in enumerate(raw_profiles)}, executable_record)
        for raw_profile in raw_profiles:
            profile = ROOT / raw_profile["profile"]
            relative = str(profile.relative_to(home))
            engine = "regex" if "reference" in relative else "regexity"
            ir = raw_profile["Ir"]
            destination = work / "profiles" / f"{index:03d}" / (relative + ".gz")
            destination.parent.mkdir(parents=True, exist_ok=True)
            with gzip.open(destination, "wb") as archive:
                archive.write(profile.read_bytes())
            if engine in records:
                raise ValueError("native source group contains duplicate engine regions")
            records[engine] = {
                **raw_profile, "Ir": ir, "sha256": raw_profile["profile_sha256"],
                "archive_profile": str(destination.relative_to(ROOT)),
                "exit_code": exit_code,
            }
        for cell in group:
            if parity and parity[1] == parity[2] and records.keys() == {"regexity", "regex"} and not exit_code:
                data = input_path.read_bytes()
                cell.update(
                    current_regex_ir=records["regex"]["Ir"], parity="matched", status="measured",
                    baseline_engine_ir=records[cell["native_key"].split("/")[-1]]["Ir"],
                    pattern=pattern[1], pattern_sha256=sha(pattern[1].encode()),
                    input_bytes=len(data), input_sha256=sha(data),
                    input_recipe={"kind": "zlib", "base64": base64.b64encode(zlib.compress(data)).decode()},
                    evidence=records, answer=int(parity[1]),
                    executable_record=executable_record, executable_attestation=attestation,
                )
                field = ("final_regexity_ir" if args.stage == "final" else
                         "family_candidate_ir" if previous is not None else "baseline_regexity_ir")
                cell[field] = records["regexity"]["Ir"]
                if args.stage != "baseline":
                    prefix = "family_candidate" if args.stage == "candidate" else "final"
                    cell[prefix + "_reference_ir"] = records["regex"]["Ir"]
            else:
                cell.update(status=("semantic_failure" if parity and parity[1] != parity[2]
                                   else "collection_failure"),
                            parity="failed" if parity else "not_run",
                            diagnostic_sha256=sha(log.encode()),
                            diagnostic_path=str((directory / "run.log").relative_to(ROOT)),
                            tool_exit_code=exit_code,
                            actual_answer=int(parity[1]) if parity else None,
                            expected_answer=int(parity[2]) if parity else None)
        report["summary"] = {"records": len(cells), "source_groups": len(groups),
                             "completed_groups": index + 1,
                             "status_counts": dict(Counter(c["status"] for c in cells))}
        save(output, report)
        if args.publish:
            save(args.publish, report)
            if args.commit_checkpoints:
                commit_checkpoint()
        print(index + 1, len(groups), report["summary"], flush=True)
    provenance["source_unchanged"] = all(
        sha((ROOT / path).read_bytes()) == digest
        for path, digest in provenance["source_sha256"].items()
    )
    if not provenance["source_unchanged"]:
        raise RuntimeError("production source changed during native collection")
    guard.assert_frozen()
    save(output, report)
    if args.publish:
        destination = args.publish.resolve()
        if not destination.is_relative_to(ROOT):
            parser.error("publish destination must be inside repository")
        save(destination, report)
        if args.commit_checkpoints:
            commit_checkpoint()
    return int(any(cell["status"] != "measured" for cell in cells))


if __name__ == "__main__":
    raise SystemExit(main())
