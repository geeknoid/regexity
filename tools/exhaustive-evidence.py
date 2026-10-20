#!/usr/bin/env python3
"""Freeze exhaustive workload obligations separately from measured evidence."""

import argparse
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import time
import tomllib

ROOT = Path(__file__).resolve().parents[1]
RUNS = ROOT / "benches/performance_runs"
sys.path.insert(0, str(RUNS))
from all_expression_instructions import (
    inventory as expression_inventory, strict_gate as expression_gate, summarize,
)
from family_replay import load, save
from pike_native import production_fingerprint, require_source

COUNT_FIELDS = (
    "jobs", "variant_jobs", "functions", "runtime_jobs", "runtime_records",
    "scope_memberships", "member_jobs", "logical_jobs", "cases", "independent_jobs",
)
NONMATCHING = {"memory", "compile_time", "codegen", "command_gungraun"}


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def command(arguments):
    return subprocess.check_output(arguments, cwd=ROOT, text=True).strip()


def inside(value):
    path = Path(value).resolve()
    if not path.is_relative_to(ROOT):
        raise ValueError("evidence and working paths must remain inside the checkout")
    return path


def module(relative, name):
    path = ROOT / relative
    sys.path.insert(0, str(path.parent))
    spec = importlib.util.spec_from_file_location(name, path)
    result = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(result)
    return result


def official_inventory():
    declared = load(RUNS / "native_source_inventory.json")
    manifest = tomllib.loads((ROOT / "crates/regexity/Cargo.toml").read_text())
    specs = {row["name"]: row for row in declared["targets"]}
    if set(specs) != {row["name"] for row in manifest["bench"]}:
        raise ValueError("official manifest and declared target sets differ")
    bounded = module("tools/official-bounded/run.py", "evidence_bounded")
    api = module("tools/official-api-suite/run.py", "evidence_api")
    operation = module("tools/official-operation-suite/run.py", "evidence_operation")
    targets = []
    for target in manifest["bench"]:
        name = target["name"]
        contract = specs[name]
        if sha(ROOT / contract["source"]) != contract["source_sha256"]:
            raise ValueError(f"declared benchmark source changed: {name}")
        grain = next(field for field in COUNT_FIELDS if field in contract)
        count = contract[grain]
        rows = None
        if name in bounded.TARGETS:
            rows = [{"selector": selector} for selector in bounded.registry(name)]
        elif name in api.TARGETS:
            rows = api.registry(name)
        elif name in operation.TARGETS:
            rows = [{"selector": selector} for selector in operation.selectors(name)]
        if rows is not None and len(rows) != count:
            raise ValueError(f"source registry count differs: {name}")
        targets.append({
            "target": name, "contract": contract, "count_field": grain,
            "declared_memberships": count, "source_registry": rows,
            "axis": "nonmatching_or_adapter" if name in NONMATCHING else "runtime",
            "status": "unmeasured", "comparable_pairs": None,
            "wins": 0, "ties": 0, "losses": 0,
            "semantic_exclusions": [],
            "qualification": (
                "No exclusion inferred from dialect, absent reference or collector gap; "
                "source registry is not a parity certificate or an instruction measurement."
            ),
        })
    return {
        "targets": targets,
        "target_count": len(targets),
        "applicable_pair_denominator": None,
        "mixed_grain_memberships_not_comparable_pairs": sum(
            row["declared_memberships"] for row in targets),
        "runtime_memberships_not_comparable_pairs": sum(
            row["declared_memberships"] for row in targets if row["axis"] == "runtime"),
        "measurement": "not_run",
        "historical_inventory_sha256": sha(RUNS / "native_source_inventory.json"),
        "qualification": (
            "Counts retain source grains, forced variants, scopes and aliases. "
            "Their sum is not an applicable-pair denominator. Memory, codegen, "
            "compile-time and adapter targets are separate axes."
        ),
    }


def prepare(args):
    require_source(args.source_ref)
    output = inside(args.output)
    output.mkdir(parents=True, exist_ok=False)
    corpus = output / "expressions.json.gz"
    expression_inventory(corpus)
    manifest = load(corpus)
    paths = {ROOT / "Cargo.toml", ROOT / "Cargo.lock", ROOT / ".cargo/config.toml"}
    paths.update((ROOT / "crates").glob("*/Cargo.toml"))
    paths.update((ROOT / "crates").glob("*/build.rs"))
    for directory in (ROOT / "crates/regexity/benches", ROOT / "tools",
                      ROOT / "crates/regexity_bench_corpus"):
        paths.update(path for path in directory.rglob("*")
                     if path.is_file()
                     and not {"target", "__pycache__", "results"}.intersection(
                         path.relative_to(directory).parts))
    report = {
        "schema": "regexity-exhaustive-evidence-v1", "stage": args.stage,
        "source_ref": command(["git", "rev-parse", args.source_ref]),
        "production_fingerprint": production_fingerprint(),
        "corpus_sha256": sha(ROOT / "expressions.json"),
        "driver_sha256": sha(Path(__file__)),
        "source_sha256": {str(path.relative_to(ROOT)): sha(path) for path in sorted(paths)},
        "tools": {name: shutil.which(name) for name in
                  ("cargo", "rustc", "valgrind", "gungraun-runner")},
        "rustc": command(["rustc", "-vV"]),
        "cargo": command(["cargo", "-V"]),
        "official": official_inventory(),
        "expressions": {
            "manifest": str(corpus.relative_to(ROOT)), "sha256": sha(corpus),
            "expressions": manifest["expression_count"],
            "declared_count_cells": manifest["declared_cells"],
            "measured_pairs": 0, "wins": 0, "ties": 0, "losses": 0,
            "unmeasured": manifest["declared_cells"], "semantic_exclusions": [],
            "scope": "13 original Count regimes, Rust dialect, exact patterns; not other APIs",
        },
        "validation": [], "collections": [],
        "global_coverage_complete": False, "all_win": False,
    }
    save(output / "campaign.json", report)
    print(json.dumps({"official_targets": report["official"]["target_count"],
                      "expression_cells": manifest["declared_cells"]}))


def checked_campaign(directory):
    report = load(directory / "campaign.json")
    require_source(report["source_ref"])
    if (production_fingerprint() != report["production_fingerprint"]
            or sha(ROOT / "expressions.json") != report["corpus_sha256"]
            or sha(Path(__file__)) != report["driver_sha256"]):
        raise ValueError("campaign source, corpus or collector identity changed")
    for relative, expected in report["source_sha256"].items():
        if sha(ROOT / relative) != expected:
            raise ValueError(f"campaign source contract changed: {relative}")
    return report


def run_validation(args):
    directory = inside(args.output)
    report = checked_campaign(directory)
    env = os.environ.copy()
    env["CARGO_BUILD_JOBS"] = "1"
    env["RUSTC_WRAPPER"] = ""
    commands = [["cargo", "build", "--locked"],
                ["cargo", "test", "--locked"],
                ["cargo", "clippy", "--workspace", "--locked", "--", "-D", "warnings"]]
    if args.offline:
        for invocation in commands:
            invocation.insert(2, "--offline")
    for invocation in commands:
        path = directory / f"validation-{len(report['validation'])}.log"
        start = time.monotonic()
        with path.open("x") as log:
            completed = subprocess.run(
                invocation, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT,
                check=False)
        report["validation"].append({
            "command": invocation, "returncode": completed.returncode,
            "duration_seconds": time.monotonic() - start,
            "environment": {key: env[key] for key in ("CARGO_BUILD_JOBS", "RUSTC_WRAPPER")},
            "log": str(path.relative_to(ROOT)), "sha256": sha(path),
            "status": "passed" if completed.returncode == 0 else "failed",
        })
        save(directory / "campaign.json", report)
    print(json.dumps(report["validation"]))
    if any(row["returncode"] != 0 for row in report["validation"]):
        raise RuntimeError("baseline validation failed; retained logs identify each failure")


def collect(args):
    directory = inside(args.output)
    report = checked_campaign(directory)
    missing = [name for name in ("valgrind", "gungraun-runner") if not shutil.which(name)]
    if missing:
        raise RuntimeError("missing required measurement tools: " + ", ".join(missing))
    work = inside(args.work)
    work.mkdir(parents=True, exist_ok=True)
    invocation = [
        sys.executable, str(RUNS / "all_expression_instructions.py"), "collect",
        "--manifest", str(ROOT / report["expressions"]["manifest"]),
        "--output", str(work / "measurements.json.gz"),
        "--work", str(work / "profiles"), "--target-dir", str(work / "build"),
        "--production-ref", report["source_ref"],
        "--shard-index", str(args.shard_index), "--shard-count", str(args.shard_count),
    ]
    if args.compile_census is not None:
        invocation.extend(("--compile-census", str(inside(args.compile_census))))
    for name in ("batch_size", "timeout_seconds", "build_timeout_seconds",
                 "expression_start", "expression_end"):
        value = getattr(args, name)
        if value is not None:
            invocation.extend(("--" + name.replace("_", "-"), str(value)))
    if args.reuse_compiled_batches:
        invocation.append("--reuse-compiled-batches")
    # The existing collector's candidate columns describe this run's counters.
    # Campaign stage remains explicit; historical baseline pins are not rewritten.
    env = os.environ.copy()
    env["CARGO_BUILD_JOBS"] = os.environ.get("CARGO_BUILD_JOBS", "2")
    env["RUSTC_WRAPPER"] = ""
    completed = subprocess.run(invocation, cwd=ROOT, env=env, check=False)
    report["collections"].append({
        "command": invocation, "returncode": completed.returncode,
        "stage": report["stage"], "shard_index": args.shard_index,
        "shard_count": args.shard_count,
        "output": str((work / "measurements.json.gz").relative_to(ROOT)),
    })
    measured = work / "measurements.json.gz"
    if measured.exists():
        summary = summarize(measured, "candidate")
        report["collections"][-1]["summary"] = summary
        save(work / "summary.json", summary)
    save(directory / "campaign.json", report)
    if completed.returncode:
        raise RuntimeError(f"collection failed with exit {completed.returncode}")


def gate(args):
    """Keep unresolved official contracts visible instead of certifying a subset."""
    directory = inside(args.output)
    campaign = checked_campaign(directory)
    manifest = inside(ROOT / campaign["expressions"]["manifest"])
    if sha(manifest) != campaign["expressions"]["sha256"]:
        raise ValueError("frozen expression manifest changed")
    expressions = expression_gate(manifest, args.expression_report, campaign["source_ref"])
    expression_path = directory / "expression-gate.json.gz"
    save(expression_path, expressions)
    validations = []
    required = {
        ("cargo", "build", "--locked"),
        ("cargo", "test", "--locked"),
        ("cargo", "clippy", "--workspace", "--locked", "--", "-D", "warnings"),
    }
    passed = set()
    for record in campaign["validation"]:
        path = inside(ROOT / record["log"])
        if sha(path) != record["sha256"]:
            raise ValueError(f"validation log changed: {path}")
        invocation = tuple(arg for arg in record["command"] if arg != "--offline")
        valid = record["returncode"] == 0 and record["status"] == "passed"
        if valid:
            passed.add(invocation)
        validations.append(record)
    official_validator = module("tools/official-evidence.py", "official_evidence")
    official = official_validator.aggregate(args.official_report, campaign["source_ref"])
    complete = expressions["comparison_coverage_complete"] and (
        expressions["native_correctness_complete"] and official["coverage_complete"])
    accepted = complete and expressions["all_win"] and official["all_win"] and required <= passed
    result = {
        "schema": "regexity-exhaustive-instruction-gate-v1",
        "source_ref": campaign["source_ref"],
        "production_fingerprint": campaign["production_fingerprint"],
        "metric": "Gungraun Ir", "strict_comparison": "regexity_Ir < regex_Ir",
        "expressions": {
            key: expressions[key] for key in
            ("denominator", "comparison_denominator", "unsupported_noncomparisons",
             "strict_wins", "statuses", "all_win", "semantic_exclusions",
             "comparison_coverage_complete", "native_correctness_complete")
        },
        "expression_evidence": {
            "path": str(expression_path.relative_to(ROOT)), "sha256": sha(expression_path),
        },
        "official": official, "validation": validations,
        "validation_complete": required <= passed,
        "global_coverage_complete": complete, "all_win": accepted,
        "blockers": [
            "Official applicable-pair denominator is unresolved; mixed grains are not summed.",
            "Original native aggregate adapters retain unresolved registries/reference gaps; "
            "warm Rust Count reports cannot substitute for cold, forced, bytes, output or set jobs.",
            "Missing collectors/references, supported semantic failures and tool failures "
            "are blocking obligations, never inferred exclusions or wins.",
            "Source-bound unsupported syntax is a visible noncomparison, never a win; "
            "its native correctness coverage remains required.",
        ],
    }
    save(directory / "gate.json", result)
    print(json.dumps({
        "official_targets": official["target_count"],
        "official_applicable_pair_denominator": official["applicable_pair_denominator"],
        "expression_denominator": expressions["denominator"],
        "expression_strict_wins": expressions["strict_wins"],
        "validation_complete": result["validation_complete"], "all_win": accepted,
    }, sort_keys=True))
    if not accepted:
        raise SystemExit(1)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    subs = parser.add_subparsers(dest="action", required=True)
    prepare_parser = subs.add_parser("prepare")
    prepare_parser.add_argument("--source-ref", required=True)
    prepare_parser.add_argument("--stage", choices=("baseline", "candidate"), required=True)
    validation = subs.add_parser("validate")
    validation.add_argument("--offline", action="store_true")
    collection = subs.add_parser("collect")
    collection.add_argument("--work", required=True)
    collection.add_argument("--shard-index", type=int, default=0)
    collection.add_argument("--shard-count", type=int, default=1)
    collection.add_argument("--compile-census", type=Path,
                            help="explicit fresh source-bound census; historical guards remain active")
    collection.add_argument("--batch-size", type=int, choices=(8, 16, 32), default=16)
    collection.add_argument("--timeout-seconds", type=int, default=300)
    collection.add_argument("--build-timeout-seconds", type=int, default=900)
    collection.add_argument("--expression-start", type=int)
    collection.add_argument("--expression-end", type=int)
    collection.add_argument("--reuse-compiled-batches", action="store_true")
    acceptance = subs.add_parser(
        "gate", help="write exhaustive acceptance checkpoint; unresolved official coverage fails")
    acceptance.add_argument("--expression-report", type=Path, action="append", default=[])
    acceptance.add_argument("--official-report", type=Path, action="append", default=[])
    for sub in (prepare_parser, validation, collection, acceptance):
        sub.add_argument("--output", required=True)
    args = parser.parse_args()
    if args.action == "prepare":
        prepare(args)
    elif args.action == "validate":
        run_validation(args)
    elif args.action == "gate":
        gate(args)
    else:
        collect(args)


if __name__ == "__main__":
    main()
