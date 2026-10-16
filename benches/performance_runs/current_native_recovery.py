#!/usr/bin/env python3
"""Run explicit native recovery partitions with finite durable proof checkpoints."""

import argparse
from collections import Counter
import fcntl
import json
import os
from pathlib import Path
import subprocess
import sys

from current_native_adapter import compact_contexts
from current_snapshot import validate_report
from family_replay import ROOT, load, save


PIN = "a7f6c029b9ecd0fbd91a2a3084b9837a0275981d"
FINGERPRINT = "87761946655ea494ba687543ca49309f8658c32bb23960bd49feaebfb2410e1f"
HERE = Path(__file__).resolve().parent


def checkpoint(partition):
    live = HERE / f"current_a7_native_recovered_shard0{partition}.json.gz"
    destination = HERE / f"current_a7_native_recovery_checkpoint_shard0{partition}.json.gz"
    report = load(live)
    compact_contexts(report)
    report["summary"] = {
        "canonical_cells": len(report["cells"]),
        "statuses": dict(Counter(row["status"] for row in report["cells"])),
        "comparisons": dict(Counter(row["comparison"] for row in report["cells"]
                                    if row.get("comparison"))),
    }
    validate_report(report, PIN)
    save(destination, report)
    relative = str(destination.relative_to(ROOT))
    with (ROOT / "target/current_a7_native_recovery/checkpoint.lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        branch = subprocess.check_output(
            ["git", "symbolic-ref", "--short", "HEAD"], cwd=ROOT, text=True,
        ).strip()
        if branch != "sswork":
            raise RuntimeError("recovery checkpoints require attached sswork")
        subprocess.run(["git", "add", "--", relative], cwd=ROOT, check=True)
        changed = subprocess.run(
            ["git", "diff", "--cached", "--quiet", "--", relative], cwd=ROOT, check=False,
        ).returncode
        if changed not in (0, 1):
            raise RuntimeError(f"cannot inspect checkpoint diff: {changed}")
        if changed:
            subprocess.run([
                "git", "commit", "--only", "-m",
                f"Checkpoint guarded native recovery partition {partition}",
                "-m", "Co-authored-by: Copilot <223556219+Copilot@users.noreply.github.com>",
                "--", relative,
            ], cwd=ROOT, check=True)
            print(json.dumps({"partition": partition, **report["summary"]}), flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--partitions", type=int, nargs="+", required=True, choices=range(8))
    args = parser.parse_args()
    if len(set(args.partitions)) != len(args.partitions):
        parser.error("partitions must be unique")
    env = os.environ.copy()
    env.update(
        CARGO_PROFILE_RELEASE_DEBUG="0", CARGO_PROFILE_RELEASE_BUILD_OVERRIDE_DEBUG="0",
        CARGO_BUILD_JOBS="1", RUSTC_WRAPPER="", REGEXITY_MUTANTS="1",
        TMPDIR=str(ROOT / "target/tmp"),
    )
    env["PATH"] = str(ROOT / "target/tools/installed/bin") + os.pathsep + env["PATH"]
    for tool in ("valgrind", "gungraun-runner"):
        subprocess.run([tool, "--version"], cwd=ROOT, env=env, check=True)
    failures = []
    for partition in args.partitions:
        work = ROOT / f"target/current_a7_native_recovery/{partition}"
        work.mkdir(parents=True, exist_ok=True)
        command = [
            sys.executable, str(HERE / "current_native_adapter.py"),
            "--partition-index", str(partition), "--stage", "final",
            "--production-ref", PIN, "--approved-combined-source-ref", PIN,
            "--expected-source-fingerprint", FINGERPRINT,
            "--output", str(HERE / f"current_a7_native_recovered_shard0{partition}.json.gz"),
            "--work", str(work / "work"),
            "--target-dir", str(ROOT / "target/current_a7_native_recovery/build"),
            "--resume", "--extend-adapters",
        ]
        checkpoint(partition)
        with (work / "controller.log").open("a") as log:
            with subprocess.Popen(command, cwd=ROOT, env=env, stdout=log,
                                  stderr=subprocess.STDOUT) as process:
                while True:
                    try:
                        result = process.wait(timeout=60)
                        break
                    except subprocess.TimeoutExpired:
                        checkpoint(partition)
        checkpoint(partition)
        if result:
            failures.append({"partition": partition, "controller_exit": result})
            print(json.dumps(failures[-1]), file=sys.stderr, flush=True)
    if failures:
        raise RuntimeError(f"native controllers failed: {failures}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
