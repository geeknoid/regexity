#!/usr/bin/env python3
"""Run one pattern/file/regime through actual Gungraun library benchmarks.

Example: python3 tools/focused-instructions/run.py --pattern 'a+' \
    --haystack path/to/input.txt --regime dense --output path/to/new-results

Requires gungraun-runner 0.19.4 and Valgrind on PATH. All eight cases are
answer-checked and warmed outside collection. Results are raw function Ir;
there is no process-startup measurement or empty-process subtraction.
"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys


ROOT = Path(__file__).resolve().parents[2]
PACKAGE = Path(__file__).resolve().parent


def command(args, **kwargs):
    return subprocess.check_output(args, cwd=ROOT, text=True, **kwargs).strip()


def digest(data):
    return hashlib.sha256(data).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pattern", required=True)
    parser.add_argument("--haystack", type=Path, required=True)
    parser.add_argument("--regime", required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--iterations", type=int, default=1)
    args = parser.parse_args()
    if args.iterations < 1:
        parser.error("--iterations must be positive")
    output = args.output.resolve()
    if not output.is_relative_to(ROOT):
        parser.error("--output must be inside the repository")
    output.mkdir(parents=True, exist_ok=False)
    data = args.haystack.read_bytes()
    data.decode("utf-8")
    haystack = output / "haystack.txt"
    haystack.write_bytes(data)
    env = os.environ.copy()
    env.update(FOCUSED_PATTERN=args.pattern, FOCUSED_HAYSTACK=str(haystack),
               FOCUSED_ITERATIONS=str(args.iterations))
    # A unique target directory prevents stale raw profiles from earlier cases.
    target = output / "target"
    env["CARGO_TARGET_DIR"] = str(target)
    manifest = PACKAGE / "Cargo.toml"
    metadata = {
        "pattern": args.pattern, "dialect": "Rust", "regime": args.regime,
        "iterations": args.iterations, "input_bytes": len(data),
        "input_sha256": digest(data), "original_input": str(args.haystack.resolve()),
        "matcher_commit": command(["git", "rev-parse", "HEAD"]),
        "baseline_matcher_commit": "acc7ef242646bb31ef705adf032d50e5cb063b5d",
        "git_status": command(["git", "status", "--porcelain"]),
        "tracked_diff_sha256": digest(subprocess.check_output(["git", "diff", "HEAD"], cwd=ROOT)),
        "rustc": command(["rustc", "-vV"]), "cargo": command(["cargo", "-V"]),
        "valgrind": command(["valgrind", "--version"]),
        "gungraun_runner": command(["gungraun-runner", "--version"]),
        "platform": command(["uname", "-a"]),
        "cpu": Path("/proc/cpuinfo").read_text(),
        "environment": {key: value for key, value in env.items()
                        if key.startswith(("CARGO_", "RUST", "FOCUSED_", "GUNGRAUN_", "VALGRIND_"))},
        "measurement": "Gungraun library function Ir; warm setup excluded; no subtraction",
        "harness_sha256": {str(path.relative_to(ROOT)): digest(path.read_bytes())
                           for path in sorted(PACKAGE.rglob("*"))
                           if path.is_file() and path.suffix in (".rs", ".py", ".toml")
                           and "target" not in path.parts},
    }
    metadata_path = output / "provenance.json"
    metadata_path.write_text(json.dumps(metadata, indent=2) + "\n")
    invocation = ["cargo", "bench", "--manifest-path", str(manifest),
                  "--bench", "focused"]
    metadata["command"] = invocation
    with (output / "run.log").open("w") as log:
        result = subprocess.run(invocation, cwd=ROOT, env=env, stdout=log,
                                stderr=subprocess.STDOUT, check=False)
    metadata["exit_code"] = result.returncode
    lock = PACKAGE / "Cargo.lock"
    if lock.exists():
        shutil.copy2(lock, output / "Cargo.lock")
        metadata["lock_sha256"] = digest(lock.read_bytes())
    metadata_path.write_text(json.dumps(metadata, indent=2) + "\n")
    if result.returncode:
        print((output / "run.log").read_text(), file=sys.stderr)
        return result.returncode
    print(output)
    return 0


if __name__ == "__main__":
    sys.exit(main())
