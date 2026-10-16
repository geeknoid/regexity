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


def source_fingerprint():
    paths = [ROOT / "Cargo.toml", ROOT / "Cargo.lock", ROOT / ".cargo/config.toml"]
    for crate in ("regexity", "regexity_macros", "regexity_macros_impl"):
        paths.extend(path for path in (ROOT / "crates" / crate).rglob("*")
                     if path.is_file() and "target" not in path.parts)
    paths.extend(path for path in PACKAGE.rglob("*")
                 if path.is_file() and path.suffix in (".rs", ".py", ".toml", ".lock")
                 and not any(part in ("target", "results", "__pycache__") for part in path.parts))
    return {str(path.relative_to(ROOT)): digest(path.read_bytes())
            for path in sorted(set(paths))}


def raw_instructions(home):
    records = []
    for path in sorted(home.rglob("*")):
        if not path.is_file() or ".out" not in path.name:
            continue
        events = None
        summary = None
        for line in path.read_text().splitlines():
            if line.startswith("events:"):
                events = line.split()[1:]
            elif line.startswith("summary:"):
                summary = line.split()[1:]
        if events and summary and "Ir" in events:
            records.append({"profile": str(path.relative_to(home)),
                            "Ir": int(summary[events.index("Ir")])})
    return records


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pattern", required=True)
    parser.add_argument("--haystack", type=Path, required=True)
    parser.add_argument("--regime", required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--iterations", type=int, default=1)
    parser.add_argument("--operations", nargs="+",
                        choices=("is-match", "is_match", "find", "captures", "count"),
                        default=["is-match", "find", "captures", "count"])
    parser.add_argument("--target-dir", type=Path, default=PACKAGE / "target")
    args = parser.parse_args()
    if args.iterations < 1:
        parser.error("--iterations must be positive")
    output = args.output.resolve()
    if not output.is_relative_to(ROOT):
        parser.error("--output must be inside the repository")
    target = args.target_dir.resolve()
    if not target.is_relative_to(ROOT):
        parser.error("--target-dir must be inside the repository")
    output.mkdir(parents=True, exist_ok=False)
    data = args.haystack.read_bytes()
    data.decode("utf-8")
    haystack = output / "haystack.txt"
    haystack.write_bytes(data)
    env = os.environ.copy()
    env.update(FOCUSED_PATTERN=args.pattern, FOCUSED_HAYSTACK=str(haystack),
               FOCUSED_ITERATIONS=str(args.iterations))
    # Share compilation, but never share raw profiles across independent cells.
    env["CARGO_TARGET_DIR"] = str(target)
    home = output / "gungraun"
    env["GUNGRAUN_HOME"] = str(home)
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
        "source_sha256": source_fingerprint(),
        "engine_versions": {"regex": "1.13.1", "gungraun": "0.19.4"},
        "source_commits": {crate: command(["git", "log", "-1", "--format=%H", "--",
                                         f"crates/{crate}"])
                           for crate in ("regexity", "regexity_macros", "regexity_macros_impl")},
    }
    metadata_path = output / "provenance.json"
    metadata_path.write_text(json.dumps(metadata, indent=2) + "\n")
    invocation = ["cargo", "bench", "--locked", "--manifest-path", str(manifest),
                  "--bench", "focused"]
    operations = list(dict.fromkeys(op.replace("-", "_") for op in args.operations))
    invocations = [invocation + ["--", f"*::{op}", "--save-summary=json",
                                "--nocapture", "--home", str(home)]
                   for op in operations]
    metadata["commands"] = invocations
    metadata_path.write_text(json.dumps(metadata, indent=2) + "\n")
    returncode = 0
    with (output / "run.log").open("w") as log:
        for invocation in invocations:
            result = subprocess.run(invocation, cwd=ROOT, env=env, stdout=log,
                                    stderr=subprocess.STDOUT, check=False)
            if result.returncode:
                returncode = result.returncode
                break
    metadata["exit_code"] = returncode
    metadata["source_unchanged"] = metadata["source_sha256"] == source_fingerprint()
    lock = PACKAGE / "Cargo.lock"
    if lock.exists():
        shutil.copy2(lock, output / "Cargo.lock")
        metadata["lock_sha256"] = digest(lock.read_bytes())
    metadata_path.write_text(json.dumps(metadata, indent=2) + "\n")
    instructions = raw_instructions(home)
    (output / "instructions.json").write_text(json.dumps(instructions, indent=2) + "\n")
    for binary in (target / "release/deps").glob("focused-*"):
        if binary.is_file() and os.access(binary, os.X_OK) and "." not in binary.name:
            destination = output / binary.name
            shutil.copy2(binary, destination)
            metadata.setdefault("executables", {})[binary.name] = digest(binary.read_bytes())
    metadata_path.write_text(json.dumps(metadata, indent=2) + "\n")
    if returncode:
        print((output / "run.log").read_text(), file=sys.stderr)
        return returncode
    if not metadata["source_unchanged"]:
        raise RuntimeError("source changed during measurement; results invalid")
    if len(instructions) != 2 * len(operations):
        raise RuntimeError(f"expected {2 * len(operations)} raw profiles, found {len(instructions)}")
    print(output)
    return 0


if __name__ == "__main__":
    sys.exit(main())
