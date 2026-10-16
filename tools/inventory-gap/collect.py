#!/usr/bin/env python3
"""Frozen-source replay of all 63 original native curated/cmp_set contracts."""

import argparse
import json
import os
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = Path(__file__).resolve().parent
HISTORY = ROOT / "benches/performance_runs/inventory_gap"
sys.path.insert(0, str(ROOT / "tools"))
from native_source import (
    BASELINE, FrozenSource, add_stage_arguments, configure_stage, digest, locked,
    save, sha, stage_fields, writable_output,
)
from recipes import materialize


def profiles(home):
    result = {}
    for path in sorted(home.rglob("*.out")):
        engine = next((name for name in ("baseline", "reference") if name in path.parts), None)
        if engine is None:
            continue
        data = path.read_bytes()
        lines = data.decode().splitlines()
        events = next((line.split()[1:] for line in lines if line.startswith("events:")), [])
        summary = next((line.split()[1:] for line in lines if line.startswith("summary:")), [])
        if "Ir" not in events or len(summary) <= events.index("Ir") or engine in result:
            raise RuntimeError(f"missing or duplicate native profile: {path}")
        header = []
        for line in data.splitlines(keepends=True):
            if line.startswith((b"ob=", b"fl=", b"fn=")):
                break
            header.append(line)
        result[engine] = {
            "Ir": int(summary[events.index("Ir")]), "profile_sha256": sha(data),
            "header_sha256": sha(b"".join(header)), "named_region": engine,
            "profile_path": str(path.relative_to(ROOT)),
            "command": next((line for line in lines if line.startswith("cmd:")), ""),
        }
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    add_stage_arguments(parser)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--export-only", action="store_true")
    parser.add_argument("--start", type=int, default=0)
    parser.add_argument("--end", type=int, default=63)
    args = parser.parse_args()
    reference = configure_stage(parser, args)
    if args.print_source_fingerprint:
        return
    if not 0 <= args.start < args.end <= 63:
        parser.error("require 0 <= start < end <= 63")
    output = writable_output(args.output or ROOT / f"target/inventory-gap/{args.stage}/results.json")
    manifest = HISTORY / "manifest.json"
    cells = json.loads(manifest.read_text())["cells"]
    if len(cells) != 63 or len({cell["id"] for cell in cells}) != 63:
        raise ValueError("original manifest must contain exactly 63 unique contracts")
    for cell in cells:
        recipe = materialize(dict(cell))
        if "input" in cell and recipe != cell["input"]:
            raise ValueError(f"source input recipe differs: {cell['id']}")
    if args.export_only:
        save(output, {"stage": args.stage, "measurement": "recipe export only; no measurements run",
                      "cells": cells, "static_costs": []})
        return
    env = os.environ.copy()
    env.update(PATH=str(ROOT / "target/tools/installed/bin") + os.pathsep + env["PATH"],
               RUSTC_WRAPPER="", CARGO_BUILD_JOBS="1", REGEXITY_MUTANTS="1",
               CARGO_TARGET_DIR=str(ROOT / "target/gap-build"))
    extra = [manifest, *HISTORY.glob("[0-9][0-9].json"),
             ROOT / "crates/regexity/examples/cmp_set.rs", ROOT / "crates/regexity/benches/sherlock.txt"]
    corpus = ROOT / "crates/regexity_bench_corpus"
    extra += [path for path in corpus.rglob("*")
              if path.is_file() and "target" not in path.relative_to(corpus).parts]
    with locked(output.with_suffix(".lock")):
        guard = FrozenSource(args, reference, PACKAGE, env, extra)
        identity = {**guard.identity, "selection": [args.start, args.end]}
        if output.exists():
            report = json.loads(output.read_text())
            if report["identity"] != identity:
                raise ValueError("resume identity differs: source/stage/harness/tools/environment/selection")
            guard.resume({key: report["identity"][key] for key in guard.identity})
            for row in report["cells"].values():
                prefix = "baseline" if args.stage == "baseline" else "family_candidate" if args.stage == "candidate" else "final"
                contract = next(cell for cell in cells if cell["id"] == row["id"])
                guard.verify_binary(row[f"{prefix}_executable"], contract)
                guard.verify_profiles(row[f"{prefix}_profiles"], row[f"{prefix}_executable"])
        else:
            report = {
                "schema": "regexity-native-inventory-gap-stages-v2", "stage": args.stage,
                "baseline_commit": BASELINE, "identity": identity, "cells": {}, "static_costs": [],
                "historical_baseline_provenance": "incomplete: measured executable SHA absent; never reconstructed",
                "measurement": "one original native invocation per engine; warmed Gungraun named-region Ir; no subtraction",
            }
        work = ROOT / "target/inventory-gap/private" / digest(str(output.relative_to(ROOT))) / digest(identity)
        for index in range(args.start, args.end):
            cell = cells[index]
            guard.assert_frozen()
            if cell["id"] in report["cells"]:
                continue
            directory = work / f"{index:02}"
            current = env.copy()
            invocation = ["cargo", "bench", "--locked", "--no-run", "--manifest-path", str(PACKAGE / "Cargo.toml"),
                          "--bench", "native"]
            if cell["id"].startswith("curated_runtime/"):
                current["REGEXITY_CORPUS_CASE"] = cell["name"]
                invocation += ["--features", "corpus"]
            else:
                current["GAP_CASE"] = str(cell["set_index"])
            binary, binary_record = guard.build(invocation, current, directory, "native", cell)
            home = directory / "profiles"
            if home.exists():
                raise ValueError(f"uncommitted profile directory exists; use a fresh output: {home}")
            logs, commands = [], []
            for engine in ("baseline", "reference"):
                log = directory / f"{engine}.log"
                commands.append(guard.profile(binary, binary_record, current, home, log, f"*::{engine}"))
                guard.verify_profiles(profiles(home), binary_record)
                logs.append(log.read_text())
            metadata = [json.loads(line.removeprefix("GAP_METADATA="))
                        for line in "\n".join(logs).splitlines() if line.startswith("GAP_METADATA=")]
            records = profiles(home)
            guard.verify_profiles(records, binary_record)
            if not metadata or set(records) != {"baseline", "reference"}:
                raise RuntimeError(f"incomplete native collection {index}: {directory}")
            if not all(record == metadata[0] for record in metadata):
                raise ValueError("engine setup recipes disagree")
            observed = metadata[0]
            for key in ("input_bytes", "input_sha256", "model"):
                if observed[key] != cell[key]:
                    raise ValueError(f"native source contract differs: {cell['id']}/{key}")
            for key in ("name", "pattern", "patterns", "unicode", "case_insensitive", "expected"):
                if key in observed and observed[key] != cell[key]:
                    raise ValueError(f"native source recipe differs: {cell['id']}/{key}")
            engine_parity = observed["ours_answer"] == observed["reference_answer"]
            expected_parity = "expected" not in cell or observed["reference_answer"] == cell["expected"]
            status = ("measured-engine-semantic-mismatch" if not engine_parity else
                      "measured-engine-parity-matched-source-expected-mismatch"
                      if not expected_parity else "measured-parity-matched")
            old = json.loads((HISTORY / f"{index:02}.json").read_text()) if args.stage != "baseline" else dict(cell)
            row = stage_fields(args.stage, old, records["baseline"]["Ir"], records["reference"]["Ir"],
                               binary_record, records, "matched" if engine_parity else "mismatch")
            prefix = "baseline" if args.stage == "baseline" else "family_candidate" if args.stage == "candidate" else "final"
            row.update({
                f"{prefix}_status": status, f"{prefix}_observed": observed,
                f"{prefix}_engine_parity": engine_parity, f"{prefix}_source_expected_parity": expected_parity,
                f"{prefix}_log_sha256": digest(logs), f"{prefix}_invocation": commands,
            })
            if args.stage == "baseline":
                row.update(status=status, observed=observed, profiles=records,
                           baseline_Ir=records["baseline"]["Ir"], current_regex_Ir=records["reference"]["Ir"],
                           engine_parity=engine_parity, source_expected_parity=expected_parity)
            report["cells"][cell["id"]] = row
            report["remaining"] = 63 - len(report["cells"])
            guard.assert_frozen()
            save(output, report)
            print(f"{index}: {status} ({args.stage})", flush=True)
        guard.assert_frozen()


if __name__ == "__main__":
    main()
