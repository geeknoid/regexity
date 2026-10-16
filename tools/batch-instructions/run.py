#!/usr/bin/env python3
"""Replay the original 1144 native batch runtime members at a frozen source pin."""

import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT / "tools"))
from native_source import (
    BASELINE, FrozenSource, add_stage_arguments, configure_stage, digest, locked,
    save, sha, stage_fields, writable_output,
)

COHORTS = ("duplicates", "structural", "components", "heterogeneous")
SIZES = (1, 2, 5, 10, 25, 100)
HAYSTACK = "a" * 32 + "b"


def profiles(home):
    result = {}
    for path in sorted(home.rglob("*.out")):
        match = re.search(r"/(regexity|reference)_(\d+)/", str(path))
        if not match:
            continue
        data = path.read_bytes()
        lines = data.decode().splitlines()
        events = next((line.split()[1:] for line in lines if line.startswith("events:")), [])
        values = next((line.split()[1:] for line in lines if line.startswith("summary:")), [])
        if "Ir" not in events or len(values) <= events.index("Ir"):
            raise RuntimeError(f"missing native Ir: {path}")
        key = (match[1], int(match[2]))
        if key in result:
            raise RuntimeError(f"duplicate native profile: {key}")
        header = []
        for line in data.splitlines(keepends=True):
            if line.startswith((b"ob=", b"fl=", b"fn=")):
                break
            header.append(line)
        result[key] = {
            "Ir": int(values[events.index("Ir")]), "profile": str(path.relative_to(ROOT)),
            "profile_sha256": sha(data), "header_sha256": sha(b"".join(header)),
            "command": next((line for line in lines if line.startswith("cmd:")), ""),
        }
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    add_stage_arguments(parser)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--baseline-results", type=Path, default=ROOT / "benches/performance_runs/batch_baseline.json")
    parser.add_argument("--cohort", choices=COHORTS)
    parser.add_argument("--size", type=int, choices=SIZES)
    parser.add_argument("--mode", choices=("independent", "batch"))
    parser.add_argument("--generate-only", action="store_true")
    args = parser.parse_args()
    reference = configure_stage(parser, args)
    if args.print_source_fingerprint:
        return 0
    output = writable_output(args.output or ROOT / f"target/batch-instructions/{args.stage}/results.json")
    registry_path = ROOT / "benches/performance_runs/source_axes.json"
    registry = json.loads(registry_path.read_text())
    contracts = {
        (cell["cohort"], cell["size"], cell["mode"], cell["member"]): cell
        for cell in registry["cells"] if cell["grain"] == "native_runtime_source_cell"
        and cell["family"] == "batch_economics"
    }
    if len(contracts) != 1144:
        raise RuntimeError(f"expected 1144 original contracts, found {len(contracts)}")
    groups = [(cohort, size, mode)
              for cohort in COHORTS if args.cohort is None or cohort == args.cohort
              for size in SIZES if args.size is None or size == args.size
              for mode in ("independent", "batch") if args.mode is None or mode == args.mode]
    for contract in contracts.values():
        recipe = contract["input_recipe"]
        if recipe["kind"] != "text" or recipe["text"].encode() != HAYSTACK.encode():
            raise ValueError(f"native input recipe differs: {contract['id']}")
        if contract["input_sha256"] != sha(HAYSTACK.encode()) or contract["input_bytes"] != len(HAYSTACK):
            raise ValueError(f"native input hash differs: {contract['id']}")
    if args.generate_only:
        save(output, {
            "schema": "regexity-native-batch-recipes-v1", "stage": args.stage,
            "measurement": "recipe export only; no measurements run",
            "build_contracts": {"count": 144, "matching_Ir": None, "status": "compiler/build-only"},
            "cells": [cell for key, cell in contracts.items() if key[:3] in groups],
        })
        return 0
    env = os.environ.copy()
    env.update(PATH=str(ROOT / "target/tools/installed/bin") + os.pathsep + env["PATH"],
               RUSTC_WRAPPER="", CARGO_BUILD_JOBS="1", REGEXITY_MUTANTS="1",
               CARGO_TARGET_DIR=str(ROOT / "target/batch-build"))
    with locked(output.with_suffix(".lock")):
        guard = FrozenSource(args, reference, PACKAGE, env, (
            registry_path, args.baseline_results, ROOT / "crates/regexity/benches/batch_economics.rs",
        ))
        identity = {**guard.identity, "selection": groups}
        if output.exists():
            report = json.loads(output.read_text())
            if report["identity"] != json.loads(json.dumps(identity)):
                raise ValueError("resume identity differs: stage/source/harness/tools/environment/selection")
            guard.resume({key: report["identity"][key] for key in guard.identity})
            for group, record in report["groups"].items():
                cohort, size, mode = group.split("/")
                size = int(size)
                recipe = {"group": group, "generated_source_sha256": record["generated_source_sha256"],
                          "contracts": [contracts[cohort, size, mode, member] for member in range(size)]}
                guard.verify_binary(record["executable"], recipe)
                guard.verify_binary(record["generator"], {"group": group})
                generated = Path(record["executable"]["environment"]["BATCH_NATIVE_SOURCE"])
                if sha(generated.read_bytes()) != record["generated_source_sha256"]:
                    raise ValueError("resumed generated native source differs")
                prefix = "baseline" if args.stage == "baseline" else "family_candidate" if args.stage == "candidate" else "final"
                for member in range(size):
                    cell = report["cells"]["source/" + contracts[cohort, size, mode, member]["id"]]
                    if cell[f"{prefix}_executable"] != record["executable"]:
                        raise ValueError("mixed executable identities in resumed native group")
                    guard.verify_profiles(cell[f"{prefix}_profiles"], record["executable"])
        else:
            report = {
                "schema": "regexity-native-batch-stages-v2", "stage": args.stage,
                "baseline_commit": BASELINE, "identity": identity,
                "measurement": "native Gungraun warmed named-region Ir; no subtraction",
                "operation": "Count", "iterations": 1, "mutation": "none",
                "historical_baseline_provenance": "incomplete: measured executable SHA absent; never reconstructed",
                "build_contracts": {"count": 144, "matching_Ir": None, "status": "compiler/build-only"},
                "groups": {}, "cells": {},
            }
        work = ROOT / "target/batch-instructions/private" / digest(str(output.relative_to(ROOT))) / digest(identity)
        work.mkdir(parents=True, exist_ok=True)
        original = json.loads(args.baseline_results.read_text())["cells"]
        for cohort, size, mode in groups:
            group = f"{cohort}/{size}/{mode}"
            guard.assert_frozen()
            if group in report["groups"]:
                continue
            directory = work / cohort / str(size) / mode
            directory.mkdir(parents=True, exist_ok=True)
            native = directory / "native.rs"
            current = env.copy()
            current["BATCH_NATIVE_SOURCE"] = str(native)
            generator, generator_record = guard.build(
                ["cargo", "build", "--locked", "--release", "--manifest-path", str(PACKAGE / "Cargo.toml"),
                 "--bin", "batch-generator"], current, directory, "batch-generator", {"group": group},
            )
            guard.verify_binary(generator_record)
            subprocess.run([str(generator), "--emit-native", cohort, str(size), mode, "none", str(native)],
                           cwd=ROOT, env=current, check=True, stdout=subprocess.DEVNULL)
            guard.assert_frozen()
            generated_sha = sha(native.read_bytes())
            recipe = {"group": group, "generated_source_sha256": generated_sha,
                      "contracts": [contracts[cohort, size, mode, member] for member in range(size)]}
            binary, binary_record = guard.build(
                ["cargo", "bench", "--locked", "--no-run", "--manifest-path", str(PACKAGE / "Cargo.toml"),
                 "--bench", "native"], current, directory, "native", recipe,
            )
            home = directory / "profiles"
            if home.exists():
                raise ValueError(f"uncommitted profile directory exists; use a fresh output: {home}")
            logs, invocations = [], []
            for member in range(size):
                for engine in ("regexity", "reference"):
                    log = directory / f"{engine}_{member}.log"
                    invocations.append(guard.profile(binary, binary_record, current, home, log,
                                                     f"*::{engine}_{member}"))
                    guard.verify_profiles(profiles(home), binary_record)
                    logs.append(log.read_text())
            if sha(native.read_bytes()) != generated_sha:
                raise RuntimeError("generated native source changed during profile")
            raw = profiles(home)
            guard.verify_profiles(raw, binary_record)
            parity = {}
            for member, answer in re.findall(r"PARITY member=(\d+) answer=(\d+)", "\n".join(logs)):
                member, answer = int(member), int(answer)
                if member in parity and parity[member] != answer:
                    raise RuntimeError(f"inconsistent parity: {group}/{member}")
                parity[member] = answer
            if len(raw) != size * 2 or len(parity) != size:
                raise RuntimeError(f"incomplete native profile collection: {group}; {directory}")
            report["groups"][group] = {
                "status": "measured", "executable": binary_record, "generator": generator_record,
                "generated_source_sha256": generated_sha, "log_sha256": digest(logs),
                "commands": invocations, "profiles": len(raw), "parity_members": len(parity),
            }
            for member in range(size):
                contract = contracts[cohort, size, mode, member]
                key = "source/" + contract["id"]
                ours, theirs = raw["regexity", member], raw["reference", member]
                old = original[key] if args.stage != "baseline" else {
                    **contract, "key": key, "baseline_key": contract["id"], "status": "measured", "parity": "matched",
                }
                cell = stage_fields(args.stage, old, ours["Ir"], theirs["Ir"], binary_record,
                                    {"regexity": ours, "reference": theirs}, "matched")
                prefix = "baseline" if args.stage == "baseline" else "family_candidate" if args.stage == "candidate" else "final"
                cell[f"{prefix}_status"] = "measured"
                cell[f"{prefix}_answer"] = parity[member]
                if args.stage == "baseline":
                    cell.update(baseline_regexity=ours, current_regex=theirs, current_regex_ir=theirs["Ir"])
                report["cells"][key] = cell
            report["remaining"] = 1144 - len(report["cells"])
            guard.assert_frozen()
            save(output, report)
            print(f"{group}: measured {len(raw)} named regions ({args.stage})", flush=True)
        guard.assert_frozen()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
