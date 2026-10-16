#!/usr/bin/env python3
"""Publish four original native APIs from the strict full feature producer."""

import argparse
import os
from pathlib import Path
import shlex
import subprocess
import sys

from family_replay import load
from pike_native import (
    ROOT, add_stage_arguments, commit_checkpoint, configure_stage,
    native_profiles, sha, write_json,
)

RUNS = ROOT / "benches/performance_runs"
INDICES = {72, 73, 77, 79}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    add_stage_arguments(parser)
    parser.add_argument("--work", type=Path, required=True)
    parser.add_argument("--publish", type=Path, required=True)
    parser.add_argument("--collected-work", action="store_true")
    parser.add_argument("--commit-checkpoints", action="store_true")
    args = parser.parse_args()
    reference, fingerprint = configure_stage(parser, args)
    if args.print_source_fingerprint:
        print(fingerprint)
        return
    if args.stage == "baseline":
        parser.error("the original feature baseline is retained, not overwritten")
    sys.path.insert(0, str(ROOT / "tools"))
    from native_source import FrozenSource, writable_output
    from native_region_artifact import verify
    work = args.work.resolve()
    output = writable_output(args.publish)
    if not work.is_relative_to(ROOT / "target"):
        parser.error("native feature work must remain inside target")
    producer = ROOT / "tools/features-warmed/run.py"
    invocation = [
        sys.executable, str(producer), "--stage", args.stage,
        "--production-ref", reference, "--expected-source-fingerprint", fingerprint,
        "--output", str(work), "--profiles", str(work / "profiles"),
    ]
    if args.stage == "final":
        invocation += ["--approved-combined-source-ref", reference]
    if not args.collected_work:
        if work.exists():
            parser.error("fresh native feature collection requires a new work directory")
        subprocess.run(invocation, cwd=ROOT, check=True)
    metadata = load(work / "provenance.json")
    args.expected_source_fingerprint = fingerprint
    env = dict(os.environ, RUSTC_WRAPPER="", CARGO_BUILD_JOBS="1",
               CARGO_TARGET_DIR=str(ROOT / "target/features-build"))
    env["PATH"] = str(ROOT / "target/tools/installed/bin") + os.pathsep + env["PATH"]
    guard = FrozenSource(args, reference, producer.parent, env, extra=(
        producer, RUNS / "native_region_artifact.py", ROOT / "tools/focused-instructions/run.py",
        *(ROOT / "crates/regexity/benches" / name for name in (
            "corpus.rs", "feature_cases.rs", "features.rs", "sherlock.txt",
            "instruction_baseline.json")),
    ))
    guard.resume(metadata["native_source_identity"])
    if metadata["exit_code"] or not metadata["source_unchanged"] or not metadata["tools_unchanged"]:
        raise ValueError("the original native feature producer did not complete its guards")
    artifact = metadata["artifact"]
    verify(artifact)
    measured = load(work / "measurements.json")
    source = load(RUNS / "pike_features_family_cf08416.json.gz")
    originals = {cell["index"]: cell for cell in source["cells"]}
    cells = [cell for cell in measured["cells"] if cell["index"] in INDICES]
    if len(cells) != 4 or {cell["index"] for cell in cells} != INDICES:
        raise ValueError("the four exact original native feature IDs are missing")
    raw = {record["profile"]: record for record in native_profiles(work / "profiles")}
    prefix = "family_candidate" if args.stage == "candidate" else "final"
    for cell in cells:
        original = originals[cell["index"]]
        for key in ("pattern", "operation", "input_sha256", "input_bytes", "reps", "flags"):
            if cell[key] != original[key]:
                raise ValueError(f"native feature source contract differs: {cell['id']}: {key}")
        for region in cell[prefix + "_profiles"].values():
            if region is None:
                continue
            path = str((work / "profiles" / region["profile"]).relative_to(ROOT))
            actual = raw[path]
            if any(region[key] != actual[key] for key in ("Ir", "profile_sha256", "header_sha256")):
                raise ValueError("native feature scalar or retained profile identity differs")
            command = shlex.split(actual["command"].removeprefix("cmd:").strip())
            if not command or command[0] != artifact["path"]:
                raise ValueError("native feature profile does not identify its private ELF")
        cell["input_recipe"] = source["inputs"][cell["input_sha256"]]
        cell["input_recipe_ref"] = cell["input_sha256"]
    verify(artifact)
    guard.assert_frozen()
    report = dict(measured, cells=cells, inputs=source["inputs"], scope=(
        "Four original native APIs; the full 157-source producer and its other results "
        "remain retained in work, never substituted with focused proxies"),
        producer_report_sha256=sha((work / "measurements.json").read_bytes()),
        packaging_controller_sha256=sha(Path(__file__).read_bytes()))
    write_json(output, report)
    if args.commit_checkpoints:
        commit_checkpoint()


if __name__ == "__main__":
    main()
