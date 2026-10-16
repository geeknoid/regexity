#!/usr/bin/env python3
"""Collect reviewer-selected structural controls through the existing focused harness."""

import argparse
from collections import Counter
import json
import os
from pathlib import Path
import subprocess
import sys

from all_expression_instructions import ROOT, command, identity, inside, load, save, sha


def collect(args):
    suite = load(inside(args.suite))
    output, work, target = map(inside, (args.output, args.work, args.target_dir))
    if output.exists():
        raise ValueError("representative output already exists; use a fresh report/work pair")
    work.mkdir(parents=True, exist_ok=False)
    pin = command("git", "rev-parse", "HEAD")
    report = {
        "schema": "regexity-representative-instruction-results-v1",
        "production_ref": pin, "suite": identity(args.suite),
        "driver": identity(Path(__file__)),
        "driver_sha256": {
            str(path.relative_to(ROOT)): sha(path.read_bytes())
            for path in (Path(__file__).resolve(), ROOT / "tools/focused-instructions/run.py")
        },
        "metric": "warmed Gungraun named-region Ir; no subtraction",
        "qualification": "Reviewer-selected structural controls, not a sealed holdout or all-expression baseline.",
        "collection_options": {"target_dir": str(target), "iterations": 1},
        "cells": [],
    }
    for pattern in suite["patterns"]:
        if args.family and pattern["family"] != args.family:
            continue
        for regime in pattern["inputs"]:
            for length in regime["lengths"]:
                data = (regime["prefix"] + regime["unit"] * length + regime["suffix"]).encode()
                report["cells"].append({
                    "id": f"representative/{pattern['id']}/{regime['id']}/{length}/count",
                    "family": pattern["family"], "partition": pattern["partition"],
                    "pattern": pattern["pattern"], "pattern_sha256": sha(pattern["pattern"].encode()),
                    "dialect": "Rust", "operation": "count", "iterations": 1,
                    "regime": f"{regime['id']}/{length}",
                    "input_sha256": sha(data), "input_bytes": len(data),
                    "input_recipe": {"prefix": regime["prefix"], "unit": regime["unit"],
                                     "repeat": length, "suffix": regime["suffix"]},
                    "status": "unmeasured", "parity": "not_run",
                })
    if not report["cells"]:
        raise ValueError("no representative cases selected")
    env = os.environ.copy()
    env.update(RUSTC_WRAPPER="", CARGO_BUILD_JOBS="1", REGEXITY_MUTANTS="1",
               CARGO_TARGET_DIR=str(target))
    report["environment"] = {key: value for key, value in env.items()
                             if key.startswith(("CARGO_", "RUST", "REGEXITY_"))}
    artifacts = {}

    def checkpoint():
        report["statuses"] = dict(Counter(row["status"] for row in report["cells"]))
        save(output, report)
        print(json.dumps(report["statuses"], sort_keys=True), flush=True)

    checkpoint()
    for row in report["cells"]:
        directory = work / sha(row["id"].encode())
        directory.mkdir()
        recipe = row["input_recipe"]
        data = (recipe["prefix"] + recipe["unit"] * recipe["repeat"] + recipe["suffix"]).encode()
        haystack = directory / "input.txt"
        haystack.write_bytes(data)
        result = directory / "focused"
        invocation = [
            sys.executable, str(ROOT / "tools/focused-instructions/run.py"),
            "--pattern", row["pattern"], "--haystack", str(haystack),
            "--regime", row["regime"], "--operations", "count", "--output", str(result),
            "--target-dir", str(target),
        ]
        if row["pattern"] in artifacts:
            invocation.extend(("--compiled-artifact", str(artifacts[row["pattern"]])))
        row["command"] = invocation
        try:
            with (directory / "controller.log").open("w") as log:
                run = subprocess.run(invocation, cwd=ROOT, env=env, stdout=log,
                                     stderr=subprocess.STDOUT, timeout=900, check=False)
        except subprocess.TimeoutExpired:
            row.update(status="resource_timeout", reason="900-second setup/build/runner watchdog; not a metric")
            checkpoint()
            continue
        if run.returncode:
            row.update(status="collection_failure", exit_code=run.returncode,
                       diagnostic_tail=(directory / "controller.log").read_text()[-3000:])
            checkpoint()
            continue
        provenance = load(result / "provenance.json")
        if (provenance["production_ref"] != pin
                or not provenance["source_unchanged"]
                or not provenance["executable_unchanged"]
                or not provenance["profile_executable_verified"]
                or provenance["input_sha256"] != row["input_sha256"]):
            raise ValueError("focused provenance does not match frozen representative contract")
        tools = {key: provenance[key] for key in ("cargo", "rustc", "valgrind", "gungraun_runner")}
        tool_hashes = provenance["artifact"]["build_identity"]["tools"]
        if report.get("tools", tools) != tools or report.get("tool_sha256", tool_hashes) != tool_hashes:
            raise ValueError("measurement tools changed during representative collection")
        report.update(tools=tools, tool_sha256=tool_hashes)
        profiles = load(result / "instructions.json")
        raw = {}
        for profile in profiles:
            engine = next((name for name in ("regexity", "reference")
                           if name + ".count" in Path(profile["profile"]).parts), None)
            if engine is None or engine in raw:
                raise ValueError("expected exactly one named-region Count profile per engine")
            raw[engine] = profile
        if set(raw) != {"regexity", "reference"}:
            raise ValueError("missing paired Count profiles")
        row.update(
            status="measured", parity="matched",
            family_candidate_regexity_ir=raw["regexity"]["Ir"],
            family_candidate_reference_ir=raw["reference"]["Ir"],
            raw_profiles=raw, focused_evidence=identity(result / "provenance.json"),
        )
        artifacts[row["pattern"]] = result / "artifact.json"
        checkpoint()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--suite", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--work", type=Path, required=True)
    parser.add_argument("--target-dir", type=Path, required=True)
    parser.add_argument("--family")
    collect(parser.parse_args())


if __name__ == "__main__":
    main()
