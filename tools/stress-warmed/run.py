#!/usr/bin/env python3
"""Collect the original stress bodies, repetitions and reductions in warmed regions."""

import argparse
import json
import os
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = Path(__file__).resolve().parent
SOURCES = tuple(ROOT / "crates/regexity/benches" / name for name in (
    "stress_gungraun.rs", "stress_suite.rs", "stress2_suite.rs",
    "stress3_suite.rs", "instruction_label.rs",
))
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "benches/performance_runs"))
from native_source import FrozenSource, add_stage_arguments, configure_stage, save, sha
from native_region_artifact import profile_header_sha256


def frozen_guard(args, env):
    return FrozenSource(args, args.production_ref, PACKAGE, env, extra=(
        ROOT / "benches/performance_runs/native_region_artifact.py",
        ROOT / "tools/focused-instructions/run.py", *SOURCES,
    ))


def read_parity(log):
    prefix = "ORIGINAL_STRESS "
    records = {line.split(prefix, 1)[1] for line in log.read_text().splitlines()
               if prefix in line}
    if len(records) != 1:
        raise ValueError("original setup must attest exactly one warmed stress case")
    return json.loads(records.pop())


def selection(index, engine):
    return f"*::{'literal_' if index == 29 else ''}{engine}"


def measure(args):
    env = os.environ.copy()
    env.update(CARGO_TARGET_DIR=str(args.target_dir), CARGO_BUILD_JOBS="1",
               CARGO_PROFILE_RELEASE_DEBUG="0", CARGO_PROFILE_RELEASE_BUILD_OVERRIDE_DEBUG="0",
               RUSTC_WRAPPER="", REGEXITY_MUTANTS="1",
               REGEXITY_ORIGINAL_STRESS_INDEX=str(args.case_index))
    guard = frozen_guard(args, env)
    recipe = {
        "suite": "stress_gungraun", "case_index": args.case_index,
        "functions": (["regexity_literal_set", "regex_crate_literal_set"]
                      if args.case_index == 29 else ["bench_regexity", "bench_regex_crate"]),
        "setup_excluded": "Original setup, input hashing, compilation and both lazy warmups",
        "source_bodies": "Original AST bodies, suite macros, reps and reductions unchanged",
        "destruction": "Original by-value destruction retained for both engines",
    }
    args.output.mkdir(parents=True, exist_ok=True)
    invocation = ["cargo", "bench", "--locked", "--manifest-path", str(PACKAGE / "Cargo.toml"),
                  "--bench", "stress_warmed", "--no-run"]
    binary, artifact = guard.build(invocation, env, args.output / "artifact",
                                   "stress_warmed", recipe)
    profiles, parity, commands = {}, {}, {}
    for engine in ("regexity", "reference"):
        home, log = args.output / engine, args.output / f"{engine}.log"
        if home.exists():
            raise ValueError("each original stress collection requires fresh region output")
        commands[engine] = guard.profile(
            binary, artifact, env, home, log, selection(args.case_index, engine))
        parity[engine] = read_parity(log)
        paths = sorted(home.rglob("*.out"))
        if len(paths) != 1:
            raise ValueError("expected one actual original named-region profile per engine")
        data = paths[0].read_bytes()
        lines = data.decode().splitlines()
        events = next(line.split()[1:] for line in lines if line.startswith("events:"))
        counts = next(line.split()[1:] for line in lines if line.startswith("summary:"))
        profiles[engine] = {
            "Ir": int(counts[events.index("Ir")]),
            "profile": str(paths[0].relative_to(ROOT)), "profile_sha256": sha(data),
            "header_sha256": profile_header_sha256(data),
            "command": next(line for line in lines if line.startswith("cmd:")),
        }
        if profiles[engine]["Ir"] <= 0:
            raise ValueError("actual named region must contain positive Ir")
    if parity["regexity"] != parity["reference"]:
        raise ValueError("paired original stress setup attestations differ")
    guard.verify_profiles(profiles, artifact)
    result = {
        "schema": "regexity-original-stress-warmed-v1", "source_identity": guard.identity,
        "artifact": artifact, "recipe": recipe, "parity": parity["regexity"],
        "profiles": profiles, "commands": commands, "source_unchanged": True,
        "measurement": "Actual paired warmed Gungraun named-region Ir; no subtraction",
    }
    save(args.output / "measurement.json", result)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    add_stage_arguments(parser)
    parser.add_argument("--case-index", type=int, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--target-dir", type=Path, required=True)
    args = parser.parse_args()
    reference = configure_stage(parser, args)
    if reference is None:
        return
    args.production_ref = reference
    if not 0 <= args.case_index <= 29:
        parser.error("original stress case index must be in 0..=29")
    for name in ("output", "target_dir"):
        path = getattr(args, name).resolve()
        if not path.is_relative_to(ROOT / "target"):
            parser.error("original artifacts and build targets must remain below target/")
        setattr(args, name, path)
    result = measure(args)
    print(json.dumps({engine: profile["Ir"] for engine, profile in result["profiles"].items()}))


if __name__ == "__main__":
    main()
