#!/usr/bin/env python3
"""Collect original stress setup, bodies, repetitions and native reductions."""

import argparse
import json
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = Path(__file__).resolve().parent
SOURCES = tuple(ROOT / "crates/regexity/benches" / name for name in (
    "stress_gungraun.rs", "stress_suite.rs", "stress2_suite.rs",
    "stress3_suite.rs", "instruction_label.rs",
))
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "benches/performance_runs"))
from native_source import FrozenSource, add_stage_arguments, configure_stage, instruction_count, save, sha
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
        raise ValueError("separate oracle must attest exactly one original stress case")
    return json.loads(records.pop())


def verify_setup(log, engine, parity):
    prefix = "ORIGINAL_STRESS_SETUP "
    records = {line.split(prefix, 1)[1] for line in log.read_text().splitlines()
               if prefix in line}
    if len(records) != 1:
        raise ValueError("native arm must attest only its own original setup")
    observed = json.loads(records.pop())
    expected = {key: value for key, value in parity.items()
                if key not in ("regexity", "reference")}
    if observed != {"engine": engine, "contract": expected}:
        raise ValueError("original native setup differs from separate oracle contract")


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
        "setup_excluded": "Exact original setup plus metadata hashing; no added engine searches",
        "source_bodies": "Original AST bodies, suite macros, reps and reductions unchanged",
        "destruction": "Original by-value destruction retained for both engines",
        "lifecycle": "Original selected setup does not search selected; reference retains its original presearch",
        "parity": "Original repeated reductions in a separate process before either profiling arm",
    }
    args.output.mkdir(parents=True, exist_ok=True)
    invocation = ["cargo", "bench", "--locked", "--manifest-path", str(PACKAGE / "Cargo.toml"),
                  "--bench", "stress_warmed", "--no-run"]
    binary, artifact = guard.build(invocation, env, args.output / "artifact",
                                   "stress_warmed", recipe)
    oracle_binary, oracle_artifact = guard.build(
        ["cargo", "build", "--release", "--locked", "--manifest-path",
         str(PACKAGE / "Cargo.toml"), "--bin", "native_parity"],
        env, args.output / "oracle-artifact", "native_parity",
        recipe | {"purpose": "Separate-process exact original reduction parity"})
    oracle_command = [str(oracle_binary)]
    oracle_log = args.output / "oracle.log"
    guard.assert_frozen()
    guard.verify_binary(oracle_artifact)
    with oracle_log.open("w") as stream:
        subprocess.run(oracle_command, cwd=ROOT, env=env, stdout=stream,
                       stderr=subprocess.STDOUT, check=True)
    guard.assert_frozen()
    guard.verify_binary(oracle_artifact)
    parity = read_parity(oracle_log)
    if (parity["index"] != args.case_index or
            parity["regexity"] != parity["reference"] or
            parity["regexity"] != parity["expected"] or
            type(parity["iterations"]) is not int or parity["iterations"] <= 0):
        raise ValueError("separate original native oracle failed selector or reduction parity")
    profiles, commands = {}, {}
    for engine in ("regexity", "reference"):
        home, log = args.output / engine, args.output / f"{engine}.log"
        if home.exists():
            raise ValueError("each original stress collection requires fresh region output")
        commands[engine] = guard.profile(
            binary, artifact, env, home, log, selection(args.case_index, engine))
        verify_setup(log, engine, parity)
        paths = sorted(home.rglob("*.out"))
        if len(paths) != 1:
            raise ValueError("expected one actual original named-region profile per engine")
        data = paths[0].read_bytes()
        lines = data.decode().splitlines()
        profiles[engine] = {
            "Ir": instruction_count(data, paths[0]),
            "profile": str(paths[0].relative_to(ROOT)), "profile_sha256": sha(data),
            "header_sha256": profile_header_sha256(data),
            "command": next(line for line in lines if line.startswith("cmd:")),
        }
        if profiles[engine]["Ir"] <= 0:
            raise ValueError("actual named region must contain positive Ir")
    guard.verify_profiles(profiles, artifact)
    result = {
        "schema": "regexity-original-stress-native-v2", "source_identity": guard.identity,
        "artifact": artifact, "recipe": recipe, "parity": parity,
        "oracle": {"artifact": oracle_artifact, "command": oracle_command,
                   "log": str(oracle_log.relative_to(ROOT)),
                   "log_sha256": sha(oracle_log.read_bytes())},
        "profiles": profiles, "commands": commands, "source_unchanged": True,
        "measurement": "Actual paired original-setup Gungraun named-region Ir; no subtraction or added warmup",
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
