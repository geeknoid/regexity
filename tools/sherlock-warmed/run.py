#!/usr/bin/env python3
"""Measure the unchanged original Sherlock functions in paired warmed regions."""

import argparse
import json
import os
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "benches/performance_runs"))
from native_source import FrozenSource, add_stage_arguments, configure_stage, instruction_count, save, sha
from native_region_artifact import profile_header_sha256


def read_parity(log):
    prefix = "ORIGINAL_SHERLOCK "
    records = {line.split(prefix, 1)[1] for line in log.read_text().splitlines()
               if prefix in line}
    if len(records) != 1:
        raise ValueError("original setup must attest exactly one warmed source case")
    return json.loads(records.pop())


def measure(args):
    borrowed = args.comparison == "borrowed"
    env = os.environ.copy()
    env.update(CARGO_TARGET_DIR=str(args.target_dir), CARGO_BUILD_JOBS="1",
               RUSTC_WRAPPER="", REGEXITY_MUTANTS="1",
               REGEXITY_ORIGINAL_SHERLOCK_INDEX=str(args.case_index))
    guard = FrozenSource(args, args.production_ref, PACKAGE, env, extra=(
        ROOT / "benches/performance_runs/native_region_artifact.py",
        ROOT / "tools/focused-instructions/run.py",
        *(ROOT / "crates/regexity/benches" / name
          for name in ("sherlock.rs", "suite.rs", "instruction_label.rs", "sherlock.txt")),
    ))
    recipe = {
        "suite": "sherlock", "case_index": args.case_index, "iterations": 1,
        "functions": [name + ("_borrowed" if borrowed else "")
                      for name in ("bench_regexity", "bench_regex_crate")],
        "comparison": args.comparison,
        "setup_excluded": "Original setup, fixture hashing, compilation and both lazy warmups",
        "source_bodies": ("Original AST bodies; borrowed input signatures"
                          if borrowed else
                          "Original AST bodies; only benchmark attributes and visibility adapted"),
        "destruction": ("Excluded for both borrowed inputs; not the original official job"
                        if borrowed else "Original by-value reference input destruction retained"),
    }
    args.output.mkdir(parents=True, exist_ok=True)
    invocation = ["cargo", "bench", "--locked", "--manifest-path", str(PACKAGE / "Cargo.toml"),
                  "--bench", "sherlock_warmed", "--no-run"]
    binary, artifact = guard.build(invocation, env, args.output / "artifact",
                                   "sherlock_warmed", recipe)
    profiles, parity, commands = {}, {}, {}
    for engine in ("regexity", "reference"):
        home, log = args.output / engine, args.output / f"{engine}.log"
        if home.exists():
            raise ValueError("each original Sherlock collection requires fresh region output")
        selection = engine + ("_borrowed" if borrowed else "")
        commands[engine] = guard.profile(binary, artifact, env, home, log, f"*::{selection}")
        parity[engine] = read_parity(log)
        paths = sorted(home.rglob("*.out"))
        if len(paths) != 1:
            raise ValueError("expected exactly one original named-region profile per engine")
        data = paths[0].read_bytes()
        lines = data.decode().splitlines()
        profiles[engine] = {
            "Ir": instruction_count(data, paths[0]),
            "profile": str(paths[0].relative_to(ROOT)), "profile_sha256": sha(data),
            "header_sha256": profile_header_sha256(data),
            "command": next(line for line in lines if line.startswith("cmd:")),
        }
    if parity["regexity"] != parity["reference"]:
        raise ValueError("paired original source setup attestations differ")
    guard.verify_profiles(profiles, artifact)
    result = {
        "schema": "regexity-original-sherlock-warmed-v1", "source_identity": guard.identity,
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
    parser.add_argument("--comparison", choices=("original", "borrowed"), default="original",
                        help="retain the official job or measure its borrowed search-only companion")
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--target-dir", type=Path, required=True)
    args = parser.parse_args()
    reference = configure_stage(parser, args)
    if reference is None:
        return
    args.production_ref = reference
    if args.case_index < 0:
        parser.error("original case index must be nonnegative")
    for name in ("output", "target_dir"):
        path = getattr(args, name).resolve()
        if not path.is_relative_to(ROOT / "target"):
            parser.error("original artifacts and build targets must remain below target/")
        setattr(args, name, path)
    result = measure(args)
    print(json.dumps({engine: profile["Ir"] for engine, profile in result["profiles"].items()}))


if __name__ == "__main__":
    main()
