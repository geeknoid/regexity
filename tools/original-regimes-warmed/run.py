#!/usr/bin/env python3
"""Collect the original performance jobs and regime loops, never generic proxies."""

import argparse
import json
import os
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "benches/performance_runs"))
from native_source import FrozenSource, add_stage_arguments, configure_stage, save, sha
from native_region_artifact import profile_header_sha256


def source_paths():
    benches = ROOT / "crates/regexity/benches"
    corpus = ROOT / "crates/regexity_bench_corpus"
    return (
        *(benches / name for name in (
            "performance.rs", "customer_suite.rs", "regime_matrix.rs",
            "regime_matrix.sh", "instruction_label.rs")),
        *(path for path in corpus.rglob("*") if path.is_file()),
        ROOT / "benches/performance_runs/native_region_artifact.py",
    )


def environment(args, repetitions):
    env = os.environ.copy()
    target = (getattr(args, "performance_target_dir", None) or args.target_dir
              if args.suite == "performance" else args.target_dir)
    env.update(
        CARGO_TARGET_DIR=str(target), CARGO_BUILD_JOBS="1",
        CARGO_PROFILE_RELEASE_DEBUG="0", CARGO_PROFILE_RELEASE_BUILD_OVERRIDE_DEBUG="0",
        RUSTC_WRAPPER="", REGEXITY_MUTANTS="1",
        REGEXITY_ORIGINAL_CASE=args.case, REGEXITY_ORIGINAL_SUITE=args.suite,
        REGEXITY_ORIGINAL_REPETITIONS=str(repetitions),
    )
    return env


def guard_for(args, repetitions):
    env = environment(args, repetitions)
    return FrozenSource(args, args.production_ref, PACKAGE, env, extra=source_paths()), env


def read_parity(path):
    prefix = "ORIGINAL_REGIMES "
    records = {line.split(prefix, 1)[1] for line in path.read_text().splitlines()
               if prefix in line}
    if len(records) != 1:
        raise ValueError("original setup must attest exactly one full native input")
    return json.loads(records.pop())


def verify(args, directory, repetitions):
    result = json.loads((directory / "measurement.json").read_text())
    guard, _ = guard_for(args, repetitions)
    guard.resume(result["source_identity"])
    guard.verify_binary(result["artifact"], result["recipe"])
    guard.verify_profiles(result["profiles"], result["artifact"])
    parity = result["parity"]
    if (result["source_unchanged"] is not True or parity["regexity"] != parity["reference"]
            or parity["iterations"] != repetitions
            or result["recipe"]["case"] != args.case
            or result["recipe"]["suite"] != args.suite):
        raise ValueError("original oracle/recipe mismatch")
    for engine in ("regexity", "reference"):
        if read_parity(directory / f"{engine}.log") != parity:
            raise ValueError("retained original setup oracle differs")
        if result["commands"][engine][:2] != [
                str(ROOT / result["artifact"]["path"]), f"*::{engine}"]:
            raise ValueError("original named region selector differs")
    return result


def measure(args, directory, repetitions):
    if (directory / "measurement.json").exists():
        return verify(args, directory, repetitions)
    directory.mkdir(parents=True, exist_ok=True)
    guard, env = guard_for(args, repetitions)
    recipe = {
        "suite": args.suite, "case": args.case, "repetitions": repetitions,
        "source_bodies": "Unchanged original AST bodies; only benchmark attributes removed",
        "setup_excluded": "Original input construction, compilation and both native lazy warmups",
        "reduction": "Native integer division by repetitions; raw region Ir retained",
        "functions": (["bench_regexity_binary", "bench_regex_crate_binary"]
                      if args.suite == "performance" and args.case == "binary"
                      else ["bench_regexity", "bench_regex_crate"]
                      if args.suite == "performance"
                      else ["Original main accumulator and repetition-loop AST",
                            "HaystackRegime::materialize", "PatternCase::ours"]),
    }
    invocation = ["cargo", "bench", "--locked", "--manifest-path", str(PACKAGE / "Cargo.toml"),
                  "--bench", "original_regimes", "--no-run"]
    if args.suite == "performance":
        invocation.extend(["--features", "performance"])
    binary, artifact = guard.build(
        invocation,
        env, directory / "artifact", "original_regimes", recipe,
    )
    profiles, parity, commands = {}, {}, {}
    for engine in ("regexity", "reference"):
        home, log = directory / engine, directory / f"{engine}.log"
        if home.exists():
            raise ValueError("incomplete original collection requires a new artifact directory")
        commands[engine] = guard.profile(binary, artifact, env, home, log, f"*::{engine}")
        parity[engine] = read_parity(log)
        paths = sorted(home.rglob("*.out"))
        if len(paths) != 1:
            raise ValueError("expected exactly one original named-region profile per engine")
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
            raise ValueError("original named region must have a positive actual Ir counter")
    if parity["regexity"] != parity["reference"]:
        raise ValueError("paired original setup attestations differ")
    guard.verify_profiles(profiles, artifact)
    result = {
        "schema": "regexity-original-regimes-warmed-v1", "source_identity": guard.identity,
        "artifact": artifact, "recipe": recipe, "parity": parity["regexity"],
        "profiles": profiles, "commands": commands, "source_unchanged": True,
        "measurement": "Actual paired warmed Gungraun named-region Ir; no subtraction",
    }
    save(directory / "measurement.json", result)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    add_stage_arguments(parser)
    parser.add_argument("--suite", choices=("performance", "regime"), required=True)
    parser.add_argument("--case", required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--target-dir", type=Path, required=True)
    parser.add_argument("--repetitions", type=int, default=1)
    args = parser.parse_args()
    reference = configure_stage(parser, args)
    if reference is None:
        return
    args.production_ref = reference
    if args.repetitions not in (1, 128):
        parser.error("original regime supports its native 1/128 repetition policy only")
    for field in ("output", "target_dir"):
        path = getattr(args, field).resolve()
        if not path.is_relative_to(ROOT / "target"):
            parser.error("artifacts and build targets must remain below target/")
        setattr(args, field, path)
    result = measure(args, args.output, args.repetitions)
    print(json.dumps({engine: profile["Ir"] for engine, profile in result["profiles"].items()}))


if __name__ == "__main__":
    main()
