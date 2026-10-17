#!/usr/bin/env python3
"""Collect one original official case, sequential native arms, without subtraction."""

import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "benches/performance_runs"))
from native_source import (
    FrozenSource, NativeBuildFailure, NativeProfileFailure, add_stage_arguments,
    configure_stage, instruction_count, save, sha,
)
from native_region_artifact import profile_header_sha256

TARGETS = {
    "backend_attribution": ("backend", "groups", ("ours", "regex")),
    "alternation_candidate_attribution": (
        "alternation", "branches", ("ours", "forced-cps", "regex")),
    "reduced_regressions": ("reduced", "name", ("ours", "regex")),
    "bounded_cps_attribution": ("bounded-cps", "name", ("ours", "regex")),
}


def source(target):
    return ROOT / "crates/regexity/benches" / (target + ".rs")


def registry(target):
    _, field, engines = TARGETS[target]
    text = source(target).read_text()
    if target == "bounded_cps_attribution":
        names = re.findall(r'^case!\(\w+,\s*\w+,\s*"([^"]+)",', text, re.MULTILINE)
        declared = json.loads(
            (ROOT / "benches/performance_runs/native_source_inventory.json").read_text())
        contract = next(row for row in declared["targets"] if row["name"] == target)
        if len(names) != 7 or len(set(names)) != 7:
            raise ValueError("original bounded CPS case registry changed")
        selectors = [f"{name}/{length}/{regime}" for name in names
                     for length in contract["lengths"] for regime in contract["regimes"]]
        if (contract["lengths"] != [256, 257, 4096]
                or contract["regimes"] != ["background", "sparse", "dense", "unicode"]
                or len(selectors) != contract["jobs"]):
            raise ValueError("complete bounded CPS contract differs")
        return selectors
    if target == "reduced_regressions":
        table = text.split("const FIXTURES: &[Fixture] = &[", 1)[1].split("\n];", 1)[0]
        fixtures = re.findall(r'\bname: "([^"]+)",', table)
        operations = ("is-match", "find", "captures", "count")
        if len(fixtures) != 3 or len(set(fixtures)) != 3:
            raise ValueError("original reduced-regression fixture registry changed")
        declared = json.loads(
            (ROOT / "benches/performance_runs/native_source_inventory.json").read_text())
        contract = next(row for row in declared["targets"] if row["name"] == target)
        if (fixtures != contract["fixtures"] or contract["jobs"] != len(fixtures) * len(operations)
                or contract["operations"] != ["IsMatch", "Find", "Captures", "Count"]):
            raise ValueError("complete original operation contract differs")
        return [f"{fixture}/{operation}" for fixture in fixtures for operation in operations]
    table = text.split("const CASES: &[Case] = &[", 1)[1].split("\n];", 1)[0]
    selectors = [int(value) for value in re.findall(r"\b" + field + r": (\d+),", table)]
    if not selectors or len(selectors) != len(set(selectors)):
        raise ValueError("original finite case registry is missing or ambiguous")
    baseline = json.loads(
        (ROOT / "crates/regexity/benches/instruction_baseline.json").read_text())
    keys = {key for key in baseline["counts"] if key.startswith(target + "/")}
    ours_label = "regexity" if target == "backend_attribution" else "selected"
    expected = {
        f"{target}/{selector}/{(ours_label if engine == 'ours' else engine)}"
        for selector in selectors for engine in engines
    }
    if keys != expected:
        raise ValueError("native source registry does not cover every official baseline arm")
    return selectors


def inventory():
    baseline = json.loads(
        (ROOT / "crates/regexity/benches/instruction_baseline.json").read_text())
    manifest = tomllib.loads((ROOT / "crates/regexity/Cargo.toml").read_text())
    declared_path = ROOT / "benches/performance_runs/native_source_inventory.json"
    declared = json.loads(declared_path.read_text())
    specs = {target["name"]: target for target in declared["targets"]}
    rows = []
    for target in manifest["bench"]:
        name = target["name"]
        keys = sorted(key for key in baseline["counts"] if key.startswith(name + "/"))
        supported = name in TARGETS
        owned_elsewhere = name in ("sherlock", "stress_gungraun")
        contract = specs.get(name)
        if contract is None:
            raise ValueError(f"official target lacks a declared exact contract: {name}")
        selectors = registry(name) if supported else None
        rows.append({
            "target": name, "source_sha256": sha(source(name).read_bytes()),
            "native_keys": keys, "native_engine_rows": len(keys),
            "status": ("collector_ready_unmeasured" if supported else
                       "external_collector_requires_current_measurement" if owned_elsewhere
                       else "collector_gap"),
            "selectors": selectors,
            "collector_case_count": len(selectors) if supported else None,
            "collector_engine_arms": list(TARGETS[name][2]) if supported else None,
            "collector_arm_count": len(selectors) * len(TARGETS[name][2]) if supported else None,
            "independent_companion_arms": ["regex"] if name == "bounded_cps_attribution" else [],
            "original_native_arm_count": (len(selectors) if name == "bounded_cps_attribution"
                                          else len(selectors) * len(TARGETS[name][2])
                                          if supported else None),
            "declared_denominator_grain": contract["grain"],
            "declared_source_matches": sha(source(name).read_bytes()) == contract["source_sha256"],
            "declared_native_contract": contract,
            "gap": None if supported else (
                "Owned by existing Sherlock/stress collector" if owned_elsewhere else
                "Native contract needs a distinct adapter; no generic replacement"),
        })
    return {"schema": "regexity-official-bounded-inventory-v1", "targets": rows,
            "historical_baseline_keys_are_not_a_complete_case_census": True,
            "declared_inventory": {
                "path": str(declared_path.relative_to(ROOT)),
                "sha256": sha(declared_path.read_bytes()),
                "source_commit": declared["source_commit"],
                "status": "Existing declared contracts, not fresh measurements or a refreshed census",
            },
            "global_coverage_complete": False}


def read_attestation(log, target, index, selector, prefix):
    records = {line.split(prefix, 1)[1] for line in log.read_text().splitlines()
               if prefix in line}
    if len(records) != 1:
        raise ValueError("setup must attest exactly one original native case")
    parity = json.loads(records.pop())
    if (parity["target"], parity["index"], parity["selector"]) != (target, index, selector):
        raise ValueError("original setup selector differs from requested case")
    if type(parity["iterations"]) is not int or parity["iterations"] <= 0:
        raise ValueError("original repetitions must be positive")
    return parity


def read_parity(log, target, index, selector):
    parity = read_attestation(log, target, index, selector, "ORIGINAL_OFFICIAL ")
    if parity["regexity"] != parity["reference"]:
        raise ValueError("original native reductions disagree")
    return parity


def measure(args):
    feature, _, engines = TARGETS[args.target]
    cold = feature in ("reduced", "bounded-cps")
    selectors = registry(args.target)
    env = os.environ.copy()
    env.update(CARGO_TARGET_DIR=str(args.target_dir), CARGO_BUILD_JOBS="1",
               CARGO_PROFILE_RELEASE_DEBUG="0", CARGO_PROFILE_RELEASE_BUILD_OVERRIDE_DEBUG="0",
               RUSTC_WRAPPER="", REGEXITY_MUTANTS="1",
               REGEXITY_OFFICIAL_CASE_INDEX=str(args.case_index),
               REGEXITY_OFFICIAL_ENGINE="ours")
    guard = FrozenSource(args, args.production_ref, PACKAGE, env, extra=(
        source(args.target), ROOT / "crates/regexity/benches/instruction_baseline.json",
        ROOT / "benches/performance_runs/native_source_inventory.json",
        ROOT / "crates/regexity/Cargo.toml",
        ROOT / "benches/performance_runs/native_region_artifact.py",
    ))
    recipe = {
        "suite": args.target, "case_index": args.case_index,
        "selector": selectors[args.case_index], "engines": engines,
        "operation": ("CapturesPresence" if feature == "backend" else
                      selectors[args.case_index].rsplit("/", 1)[1] if feature == "reduced"
                      else "Count"),
        "source_bodies": "Original declarations, setup and native reduction AST; no rewritten closures",
        "build_shard": "Only the selected original CASES/FIXTURES entry and its matcher declarations",
        "original_case_mapping": {
            "fixture_index": (args.case_index // 4 if feature == "reduced" else
                              args.case_index // 12 if feature == "bounded-cps" else args.case_index),
            "selector": selectors[args.case_index],
        },
        "setup_excluded": (
            "Original CLI setup, reference compilation and input hashing; no engine execution"
            if cold else "Original CLI setup, reference compilation, input hashing and all native warmups"),
        "parity_lifecycle": ("Separate native process before fresh measured processes" if cold
                             else "Original warm setup retained"),
        "destruction": (
            "Original exported Count boundary borrows case/input; materialization/destruction excluded"
            if feature == "bounded-cps" else
            "Owned reference and any owned input move into reduction boundary and are destroyed inside"),
        "reference": ("Independent regex find_iter Count through a runtime count pointer and black-box text"
                      if feature == "bounded-cps" else "Original native independent engine arm"),
        "independent_companion_arms": ["regex"] if feature == "bounded-cps" else [],
        "cli_excluded": "Argument allocation, --empty subtraction branch and result printing",
        "iterations": "Original native repetitions expression or ITERATIONS constant; no overrides",
    }
    args.output.mkdir(parents=True, exist_ok=False)
    parity_artifact = None
    isolated_parity = None
    if cold:
        parity_invocation = [
            "cargo", "build", "--release", "--locked", "--manifest-path", str(PACKAGE / "Cargo.toml"),
            "--no-default-features", "--features", feature, "--bin", "native_parity",
        ]
        parity_binary, parity_artifact = guard.build(
            parity_invocation, env, args.output / "parity-artifact", "native_parity", recipe)
        parity_log = args.output / "parity.log"
        guard.assert_frozen()
        guard.verify_binary(parity_artifact)
        with parity_log.open("w") as stream:
            completed = subprocess.run(
                [str(parity_binary)], cwd=ROOT, env=env, stdout=stream,
                stderr=subprocess.STDOUT, check=False)
        guard.assert_frozen()
        guard.verify_binary(parity_artifact)
        if completed.returncode:
            raise ValueError(f"isolated native parity failed ({completed.returncode}): {parity_log}")
        isolated_parity = read_parity(
            parity_log, args.target, args.case_index, selectors[args.case_index])
    invocation = [
        "cargo", "bench", "--locked", "--manifest-path", str(PACKAGE / "Cargo.toml"),
        "--no-default-features", "--features", feature, "--bench", "official_bounded", "--no-run",
    ]
    binary, artifact = guard.build(
        invocation, env, args.output / "artifact", "official_bounded", recipe)
    profiles, parities, commands = {}, {}, {}
    for engine in engines:
        # FrozenSource binds the full profiling environment, so use a private
        # build identity per arm even when Cargo reuses the compiled executable.
        arm_env = env | {"REGEXITY_OFFICIAL_ENGINE": engine}
        arm_guard = FrozenSource(args, args.production_ref, PACKAGE, arm_env, extra=guard.extra)
        arm_binary, arm_artifact = (binary, artifact) if engine == "ours" else arm_guard.build(
            invocation, arm_env, args.output / f"artifact-{engine}", "official_bounded", recipe)
        home, log = args.output / engine, args.output / f"{engine}.log"
        commands[engine] = arm_guard.profile(
            arm_binary, arm_artifact, arm_env, home, log, "*::native")
        if cold:
            attestation = read_attestation(
                log, args.target, args.case_index, selectors[args.case_index],
                "ORIGINAL_OFFICIAL_INPUT ")
            expected = {key: value for key, value in isolated_parity.items()
                        if key not in ("regexity", "reference", "forced-cps")}
            if attestation != expected:
                raise ValueError("cold measured input differs from isolated parity input")
            parities[engine] = isolated_parity
        else:
            parities[engine] = read_parity(
                log, args.target, args.case_index, selectors[args.case_index])
        paths = sorted(home.rglob("*.out"))
        if len(paths) != 1:
            raise ValueError("expected one original named-region raw profile per engine")
        data = paths[0].read_bytes()
        profile = {
            "Ir": instruction_count(data, paths[0]),
            "profile": str(paths[0].relative_to(ROOT)), "profile_sha256": sha(data),
            "header_sha256": profile_header_sha256(data),
            "command": next(line for line in data.decode().splitlines() if line.startswith("cmd:")),
        }
        arm_guard.verify_profiles({engine: profile}, arm_artifact)
        profiles[engine] = profile | {
            "artifact": arm_artifact, "source_identity": arm_guard.identity}
    if any(parity != parities["ours"] for parity in parities.values()):
        raise ValueError("original paired setup attestations differ")
    guard.assert_frozen()
    result = {
        "schema": "regexity-original-official-bounded-v1",
        "source_identity": guard.identity, "recipe": recipe,
        "parity": parities["ours"], "profiles": profiles, "commands": commands,
        "isolated_parity_artifact": parity_artifact,
        "measurement": "Actual positive native Gungraun named-region Ir; no proxy or subtraction",
        "inventory": inventory(), "source_unchanged": True, "global_coverage_complete": False,
        "rows": [
            {
                "target": target, "case_index": index, "selector": selector,
                "engine": engine,
                "arm_contract": ("independent_reference_companion"
                                 if target == "bounded_cps_attribution" and engine == "regex"
                                 else "original_official_arm"),
                "status": ("measured" if (target, index) == (args.target, args.case_index)
                           else "unmeasured"),
                "Ir": profiles[engine]["Ir"] if (target, index) == (
                    args.target, args.case_index) else None,
            }
            for target, (_, _, native_engines) in TARGETS.items()
            for index, selector in enumerate(registry(target))
            for engine in native_engines
        ],
    }
    save(args.output / "measurement.json", result)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    add_stage_arguments(parser)
    parser.add_argument("--inventory", action="store_true")
    parser.add_argument("--target", choices=tuple(TARGETS))
    parser.add_argument("--case-index", type=int)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--target-dir", type=Path)
    args = parser.parse_args()
    if args.inventory:
        print(json.dumps(inventory(), sort_keys=True, indent=2))
        return
    if args.print_source_fingerprint:
        configure_stage(parser, args)
        return
    if any(getattr(args, name) is None for name in ("target", "case_index", "output", "target_dir")):
        parser.error("collection requires --target, --case-index, --output and --target-dir")
    if not 0 <= args.case_index < len(registry(args.target)):
        parser.error("case index is outside the original registry")
    for name in ("output", "target_dir"):
        path = getattr(args, name).resolve()
        if not path.is_relative_to(ROOT / "target"):
            parser.error("artifacts and build targets must remain below target/")
        setattr(args, name, path)
    args.production_ref = configure_stage(parser, args)
    try:
        result = measure(args)
    except (NativeBuildFailure, NativeProfileFailure) as error:
        save(args.output / "failure.json", {
            "status": "native_build_failed" if isinstance(error, NativeBuildFailure)
            else "native_profile_failed",
            "target": args.target, "case_index": args.case_index,
            "error": str(error), "inventory": inventory(),
            "global_coverage_complete": False,
        })
        raise
    print(json.dumps({engine: value["Ir"] for engine, value in result["profiles"].items()}))


if __name__ == "__main__":
    main()
