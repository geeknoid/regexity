#!/usr/bin/env python3
"""Exact official batch members and cold unpaired literal-set named-region Ir."""

import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import sys

PACKAGE = Path(__file__).resolve().parent
ROOT = PACKAGE.parents[1]
sys.path.insert(0, str(PACKAGE))
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "benches/performance_runs"))
from matrix import APPROVED, COHORTS, MODES, SIZES, SOURCES, inventory
from native_source import (
    FrozenSource, add_stage_arguments, configure_stage, digest, environment,
    instruction_count, locked, require_committed_source, save, sha, writable_output,
)
from native_region_artifact import profile_header_sha256


def oracle_records(log, contracts):
    lines = [line.removeprefix("OFFICIAL_BATCH_ORACLE ") for line in log.read_text().splitlines()
             if line.startswith("OFFICIAL_BATCH_ORACLE ")]
    if len(lines) != 1:
        raise ValueError("separate oracle must emit exactly one ordered member certificate")
    records = json.loads(lines[0])
    if not isinstance(records, list) or len(records) != len(contracts):
        raise ValueError("oracle membership count differs")
    for observed, contract in zip(records, contracts, strict=True):
        for key in ("member", "iterations", "input_bytes", "input_sha256", "reference_status"):
            if type(observed.get(key)) is not type(contract[key]) or observed[key] != contract[key]:
                raise ValueError(f"separate oracle {key} differs: {contract['id']}")
        if type(observed.get("regexity")) is not int or observed["regexity"] < 0:
            raise ValueError("invalid original Count result")
        if contract["suite"] == "batch":
            if (observed.get("pattern") != contract["pattern"]
                    or type(observed.get("reference")) is not int
                    or observed["regexity"] != observed["reference"]):
                raise ValueError("genuine original regex reference or member pattern differs")
        elif observed.get("reference") is not None or observed["regexity"] != contract["expected"]:
            raise ValueError("unpaired literal original assertion differs; no invented reference")
    return records


def profile_record(path):
    data = path.read_bytes()
    commands = [line for line in data.decode().splitlines() if line.startswith("cmd:")]
    if len(commands) != 1:
        raise ValueError("profile requires exactly one original executable command")
    return {
        "Ir": instruction_count(data, path), "profile": str(path.relative_to(ROOT)),
        "profile_sha256": sha(data), "header_sha256": profile_header_sha256(data),
        "command": commands[0],
    }


def selectors(contracts):
    if contracts[0]["suite"] == "literal":
        return [(0, "regexity", "*::dictionary")]
    return [(cell["member"], engine, f"*::{engine}_{cell['member']}")
            for cell in contracts for engine in ("regexity", "reference")]


def verify(guard, result, contracts, group):
    if (result.get("schema") != "regexity-official-batch-certificate-v1"
            or result["group"] != group or result["contracts"] != contracts
            or result.get("certificate_sha256") != digest({
                key: value for key, value in result.items() if key != "certificate_sha256"})):
        raise ValueError("resumed certificate/ordered membership differs")
    guard.resume(result["identity"])
    guard.verify_binary(result["artifact"], result["recipe"])
    guard.verify_binary(result["oracle_artifact"], result["recipe"] | {"purpose": "separate_process_oracle"})
    if result["recipe"]["contracts"] != digest(contracts):
        raise ValueError("native recipe is not bound to original memberships")
    for item in result["retained"]:
        if sha((ROOT / item["path"]).read_bytes()) != item["sha256"]:
            raise ValueError("changed retained source, oracle, generator, or driver log")
    if result["oracle_command"] != [str(ROOT / result["oracle_artifact"]["path"])]:
        raise ValueError("oracle invocation differs from its private executable")
    native = ROOT / result["native_source"]
    if sha(native.read_bytes()) != result["native_source_sha256"]:
        raise ValueError("retained actual native source differs")
    if oracle_records(ROOT / result["oracle_log"], contracts) != result["oracle"]:
        raise ValueError("retained separate-process oracle differs")
    if result["generator"] is not None:
        guard.verify_binary(result["generator"], {"group": group, "purpose": "original_codegen"})
        source = ROOT / result["generated_source"]
        if sha(source.read_bytes()) != result["recipe"]["generated_source_sha256"]:
            raise ValueError("actual generated Rust differs")
    expected = selectors(contracts)
    if set(result["profiles"]) != {f"{member}/{engine}" for member, engine, _ in expected}:
        raise ValueError("missing or extra native profile memberships")
    guard.verify_profiles(result["profiles"], result["artifact"])
    for member, engine, selector in expected:
        key = f"{member}/{engine}"
        command = result["commands"][key]
        if command[:3] != [str(ROOT / result["artifact"]["path"]), selector, "--nocapture"]:
            raise ValueError("native invocation no longer selects the original member arm")
        profile = result["profiles"][key]
        if profile_record(ROOT / profile["profile"]) != {
                name: value for name, value in profile.items()
                if name not in ("executable_sha256", "identity_sha256")}:
            raise ValueError("raw positive Ir certificate differs")
        if contracts[0]["suite"] == "batch":
            log = ROOT / result["logs"][key]
            parity = re.findall(r"^PARITY member=(\d+) answer=(\d+)$", log.read_text(), re.MULTILINE)
            answer = result["oracle"][member]["regexity"]
            if parity != [(str(member), str(answer))]:
                raise ValueError("original measured setup parity/warming differs from oracle")
    return result


def collect(args, group, contracts, guard, base_env):
    directory = args.artifacts / digest(group)
    certificate = directory / "certificate.json"
    if certificate.exists():
        return verify(guard, json.loads(certificate.read_text()), contracts, group)
    if directory.exists():
        raise ValueError(f"incomplete native group rejected; retain it and use fresh --artifacts: {directory}")
    directory.mkdir(parents=True, mode=0o700)
    env = base_env.copy()
    retained = []
    generator_record = None
    native = None
    if contracts[0]["suite"] == "batch":
        native = directory / "generated.rs"
        generator_env = env | {"BATCH_SUITE_KIND": "literal"}
        generator, generator_record = guard.build(
            ["cargo", "build", "--release", "--locked", "--manifest-path", str(PACKAGE / "Cargo.toml"),
             "--bin", "official-batch-generator"],
            generator_env, directory / "generator", "official-batch-generator",
            {"group": group, "purpose": "original_codegen"},
        )
        cohort, size, mode = group.split("/")
        command = [str(generator), "--emit-native", cohort, size, mode, "none", str(native)]
        guard.assert_frozen()
        guard.verify_binary(generator_record)
        with (directory / "generator.log").open("w") as stream:
            subprocess.run(command, cwd=ROOT, env=generator_env, stdout=stream,
                           stderr=subprocess.STDOUT, check=True)
        guard.assert_frozen()
        guard.verify_binary(generator_record)
        retained.extend([native, directory / "generator.log"])
        env.update(BATCH_SUITE_KIND="batch", BATCH_NATIVE_SOURCE=str(native), BATCH_SIZE=size)
    else:
        command = None
        env["BATCH_SUITE_KIND"] = "literal"
    recipe = {
        "group": group, "contracts": digest(contracts), "operation": "Count", "iterations": 1,
        "generated_source_sha256": sha(native.read_bytes()) if native else None,
        "callbacks": "original generated native Rust unchanged" if native else "original dictionary AST",
        "setup": contracts[0]["temperature"], "extra_warmup": False,
        "reference": contracts[0]["reference_status"],
    }
    oracle, oracle_artifact = guard.build(
        ["cargo", "build", "--release", "--locked", "--manifest-path", str(PACKAGE / "Cargo.toml"),
         "--bin", "official-batch-oracle"],
        env, directory / "oracle", "official-batch-oracle",
        recipe | {"purpose": "separate_process_oracle"},
    )
    oracle_log = directory / "oracle.log"
    guard.assert_frozen()
    guard.verify_binary(oracle_artifact)
    with oracle_log.open("w") as stream:
        subprocess.run([str(oracle)], cwd=ROOT, env=env, stdout=stream,
                       stderr=subprocess.STDOUT, check=True)
    guard.assert_frozen()
    guard.verify_binary(oracle_artifact)
    records = oracle_records(oracle_log, contracts)
    retained.append(oracle_log)
    native_source = directory / "actual-native.rs"
    guard.assert_frozen()
    with native_source.open("wb") as stream:
        subprocess.run([str(oracle), "--native-source"], cwd=ROOT, env=env, stdout=stream, check=True)
    guard.assert_frozen()
    guard.verify_binary(oracle_artifact)
    if native is not None and native_source.read_bytes() != native.read_bytes():
        raise ValueError("actual compiled native source differs from original generator output")
    retained.append(native_source)
    binary, artifact = guard.build(
        ["cargo", "bench", "--locked", "--manifest-path", str(PACKAGE / "Cargo.toml"),
         "--bench", "official_batch", "--no-run"],
        env, directory / "artifact", "official_batch", recipe,
    )
    profiles, commands, logs = {}, {}, {}
    for member, engine, selector in selectors(contracts):
        key = f"{member}/{engine}"
        log = directory / f"{member}-{engine}.log"
        home = directory / f"{member}-{engine}-profiles"
        commands[key] = guard.profile(binary, artifact, env, home, log, selector)
        paths = sorted(home.rglob("*.out"))
        if len(paths) != 1:
            raise ValueError("each original member arm requires exactly one raw named-region profile")
        profiles[key] = profile_record(paths[0])
        logs[key] = str(log.relative_to(ROOT))
        retained.append(log)
    guard.verify_profiles(profiles, artifact)
    result = {
        "schema": "regexity-official-batch-certificate-v1", "group": group,
        "identity": guard.identity, "contracts": contracts, "recipe": recipe,
        "artifact": artifact, "oracle_artifact": oracle_artifact, "oracle": records,
        "oracle_command": [str(oracle)], "oracle_log": str(oracle_log.relative_to(ROOT)),
        "generator": generator_record, "generator_command": command,
        "generated_source": str(native.relative_to(ROOT)) if native else None,
        "native_source": str(native_source.relative_to(ROOT)),
        "native_source_sha256": sha(native_source.read_bytes()),
        "profiles": profiles, "commands": commands, "logs": logs,
        "retained": [{"path": str(path.relative_to(ROOT)), "sha256": sha(path.read_bytes())}
                     for path in retained],
    }
    result["certificate_sha256"] = digest(result)
    verify(guard, result, contracts, group)
    save(certificate, result)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    add_stage_arguments(parser)
    parser.add_argument("--inventory-only", action="store_true")
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--artifacts", type=Path, default=ROOT / "target/official-batch-suite/artifacts")
    parser.add_argument("--target-dir", type=Path, default=ROOT / "target/official-batch-suite/build")
    parser.add_argument("--suite", choices=("all", "batch", "literal"), default="all")
    parser.add_argument("--cohort", choices=COHORTS)
    parser.add_argument("--size", type=int, choices=SIZES)
    parser.add_argument("--mode", choices=MODES)
    args = parser.parse_args()
    matrix = inventory()
    output = writable_output(args.output)
    if args.inventory_only:
        save(output, matrix)
        return
    reference = configure_stage(parser, args)
    if reference is None:
        return
    if reference != APPROVED:
        parser.error("this finite official collection is pinned to the approved production commit")
    require_committed_source(reference)
    for field in ("artifacts", "target_dir"):
        path = getattr(args, field).resolve()
        if not path.is_relative_to(ROOT / "target"):
            parser.error("native artifacts/builds must remain inside checkout target/")
        setattr(args, field, path)
    env = os.environ.copy()
    for name in ("BATCH_SUITE_KIND", "BATCH_NATIVE_SOURCE", "BATCH_SIZE"):
        if name in env:
            parser.error(f"external {name} is not an admitted build selector")
    env.update(CARGO_BUILD_JOBS="1", CARGO_TARGET_DIR=str(args.target_dir), RUSTC_WRAPPER="",
               REGEXITY_MUTANTS="1", CARGO_PROFILE_RELEASE_DEBUG="0",
               CARGO_PROFILE_RELEASE_BUILD_OVERRIDE_DEBUG="0")
    guard = FrozenSource(args, reference, PACKAGE, env, extra=(
        *SOURCES, ROOT / "benches/performance_runs/source_axes.json",
        ROOT / "benches/performance_runs/native_region_artifact.py",
    ))
    groups = {}
    for cell in matrix["cells"]:
        if args.suite != "all" and cell["suite"] != args.suite:
            continue
        if cell["suite"] == "batch":
            if any(selected is not None and cell[key] != selected for key, selected in (
                    ("cohort", args.cohort), ("size", args.size), ("mode", args.mode))):
                continue
            group = f"{cell['cohort']}/{cell['size']}/{cell['mode']}"
        else:
            group = "literal"
        groups.setdefault(group, []).append(cell)
    selection = list(groups)
    with locked(output.with_suffix(".lock")):
        if output.exists():
            report = json.loads(output.read_text())
            if (report["identity"] != guard.identity or report["selection"] != selection
                    or report["inventory"] != matrix):
                raise ValueError("resume source/environment/selection/inventory differs")
        else:
            report = {"schema": "regexity-official-batch-report-v1", "identity": guard.identity,
                      "selection": selection, "inventory": matrix, "groups": {},
                      "measurement": "actual native named-region positive Ir; never compiler/wallclock proxy",
                      "cells": {cell["id"]: dict(cell) for cell in matrix["cells"]}}
            save(output, report)
        for group, contracts in groups.items():
            result = collect(args, group, contracts, guard, env)
            if group in report["groups"] and report["groups"][group] != result:
                raise ValueError("resumed report differs from retained native certificate")
            report["groups"][group] = result
            for cell in contracts:
                member = cell["member"]
                row = report["cells"][cell["id"]]
                row.update(
                    status="measured" if cell["suite"] == "batch" else "measured_unpaired_missing_reference",
                    oracle_status="matched_original_reference" if cell["suite"] == "batch"
                    else "original_assertion_only_missing_reference",
                    regexity_ir=result["profiles"][f"{member}/regexity"]["Ir"],
                    reference_ir=(result["profiles"][f"{member}/reference"]["Ir"]
                                  if cell["suite"] == "batch" else None),
                    certificate_sha256=result["certificate_sha256"],
                )
            report["not_run_jobs"] = sum(cell["status"] == "not_run" for cell in report["cells"].values())
            report["all_coverage_win"] = False
            guard.assert_frozen()
            save(output, report)
            print(f"{group}: {len(contracts)} original members retained", flush=True)


if __name__ == "__main__":
    main()
