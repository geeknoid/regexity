#!/usr/bin/env python3
"""Collect exact canonical feature workloads as warmed Gungraun named-region Ir."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = Path(__file__).resolve().parent
BASELINE = "1f46101dcaaa9fbea8a93d346768ffc6838b0c8c"
sys.path.insert(0, str(ROOT / "benches/performance_runs"))
from native_region_artifact import build_lock, collect, focused, profile_header_sha256, snapshot
sys.path.insert(0, str(ROOT / "tools"))
from native_source import FrozenSource, add_stage_arguments, configure_stage, stage_fields, writable_output


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def command(args):
    return subprocess.check_output(args, cwd=ROOT, text=True).strip()


def sources():
    paths = [ROOT / "Cargo.lock", ROOT / "Cargo.toml"]
    for crate in ("regexity", "regexity_macros", "regexity_macros_impl"):
        paths.extend(p for p in (ROOT / "crates" / crate / "src").rglob("*") if p.is_file())
        paths.append(ROOT / "crates" / crate / "Cargo.toml")
    paths.extend(ROOT / "crates/regexity/benches" / name for name in
                 ("corpus.rs", "feature_cases.rs", "features.rs", "sherlock.txt",
                  "instruction_baseline.json"))
    paths.extend(p for p in PACKAGE.rglob("*") if p.is_file()
                 and p.suffix in (".rs", ".py", ".toml", ".lock"))
    paths.extend((ROOT / "benches/performance_runs/native_region_artifact.py",
                 ROOT / "tools/focused-instructions/run.py"))
    return {str(p.relative_to(ROOT)): digest(p) for p in sorted(paths)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path,
                        default=ROOT / "benches/performance_runs/features_warmed")
    add_stage_arguments(parser)
    parser.add_argument("--profiles", type=Path, default=ROOT / "target/features-profiles")
    parser.add_argument("--target-dir", type=Path, default=ROOT / "target/features-build")
    parser.add_argument("--case-index", type=int, action="append",
                        help="Select an original zero-based source case; repeat for a subset")
    args = parser.parse_args()
    indices = sorted(set(args.case_index)) if args.case_index else list(range(157))
    if any(index < 0 or index >= 157 for index in indices):
        parser.error("--case-index must be in 0..156")
    reference = configure_stage(parser, args)
    if reference is None:
        return
    args.production_ref = reference
    output = args.output.resolve()
    assert output.is_relative_to(ROOT)
    writable_output(output / "provenance.json")
    profile_root = args.profiles.resolve()
    assert profile_root.is_relative_to(ROOT / "target")
    assert not profile_root.exists(), "use a fresh profile directory for each collection"
    target = args.target_dir.resolve()
    assert target.is_relative_to(ROOT / "target")
    output.mkdir(parents=True, exist_ok=True)
    env = os.environ.copy()
    env.update(RUSTC_WRAPPER="", CARGO_BUILD_JOBS="1",
               CARGO_TARGET_DIR=str(target))
    env["PATH"] = str(ROOT / "target/tools/installed/bin") + os.pathsep + env["PATH"]
    guard = FrozenSource(args, reference, PACKAGE, env, extra=(
        Path(__file__), ROOT / "benches/performance_runs/native_region_artifact.py",
        ROOT / "tools/focused-instructions/run.py",
        *(ROOT / "crates/regexity/benches" / name for name in
          ("corpus.rs", "feature_cases.rs", "features.rs", "sherlock.txt",
           "instruction_baseline.json")),
    ))
    manifest = str(PACKAGE / "Cargo.toml")
    build = ["cargo", "run", "--locked", "--release", "--manifest-path", manifest,
             "--bin", "inventory", "--", *(str(index) for index in indices)]
    with build_lock(target):
        guard.assert_frozen()
        inventory = json.loads(subprocess.check_output(build, cwd=ROOT, env=env))
        guard.assert_frozen()
    canonical = json.loads((ROOT / "crates/regexity/benches/instruction_baseline.json").read_text())
    keys = {key for key in canonical["counts"] if key.startswith("features/")}
    assert len(inventory) == len(indices)
    assert {cell["index"] for cell in inventory} == set(indices)
    assert {cell["canonical_id"] for cell in inventory}.issubset(keys)
    if args.case_index is None:
        assert {cell["canonical_id"] for cell in inventory} == keys
    for cell in inventory:
        recipe = {
            "corpus": cell["corpus"], "operation": cell["operation"],
            "reps": cell["reps"], "flags": cell["flags"],
            "recipe_source_sha256": digest(ROOT / "crates/regexity/benches/corpus.rs"),
        }
        cell["input_recipe_sha256"] = hashlib.sha256(
            json.dumps(recipe, sort_keys=True).encode()).hexdigest()
    (output / "inventory.json").write_text(json.dumps(inventory, indent=2) + "\n")
    before = sources()
    tracked_sources = set(command(["git", "ls-files"]).splitlines())
    assert set(before).issubset(tracked_sources), (
        "measurement source must be committed, including Cargo's src/bin helpers")
    production_paths = [
        "crates/regexity/src", "crates/regexity_macros/src",
        "crates/regexity_macros_impl/src",
    ]
    if args.stage == "baseline":
        assert not command(["git", "diff", BASELINE, "--", *production_paths]), (
            "baseline collection requires unmodified production source")
    metadata = {
        "stage": args.stage,
        "production_ref": reference,
        "native_source_identity": guard.identity,
        "final_combined": None,
        "baseline_production_commit": BASELINE,
        "measured_commit": reference,
        "controller_commit": command(["git", "rev-parse", "HEAD"]),
        "selected_case_indices": indices,
        "selection_complete": len(indices) == 157,
        "named_ref": command(["git", "symbolic-ref", "--short", "HEAD"]),
        "git_status": command(["git", "status", "--porcelain"]),
        "source_sha256": before,
        "rustc": command(["rustc", "-vV"]),
        "cargo": command(["cargo", "-V"]),
        "valgrind": subprocess.check_output(["valgrind", "--version"], env=env, text=True).strip(),
        "gungraun_runner": subprocess.check_output(
            ["gungraun-runner", "--version"], env=env, text=True).strip(),
        "regex_version": "1.13.1",
        "measurement": "Raw Gungraun warmed named library-region Ir; no subtraction or wall time",
        "setup_excluded": "Corpus materialization, regex compilation, both engine lazy warm-up, allocations of Input",
        "backend": "native; no forced-backend substitution",
        "input_recipe_source_sha256": digest(ROOT / "crates/regexity/benches/corpus.rs"),
        "feature_source_sha256": digest(ROOT / "crates/regexity/benches/feature_cases.rs"),
        "host": command(["uname", "-a"]),
        "valgrind_source_url": "https://sourceware.org/pub/valgrind/valgrind-3.26.0.tar.bz2",
        "valgrind_source_sha256": "8d54c717029106f1644aadaf802ab9692e53d93dd015cbd19e74190eba616bd7",
    }
    invocation = ["cargo", "bench", "--locked", "--manifest-path", manifest,
                  "--bench", "features_warmed", "--no-run", "--message-format=json"]
    metadata["build_command"] = invocation
    (output / "provenance.json").write_text(json.dumps(metadata, indent=2) + "\n")
    with build_lock(Path(env["CARGO_TARGET_DIR"])):
        guard.assert_frozen()
        with (output / "build.log").open("w") as log:
            result = subprocess.run(invocation, cwd=ROOT, env=env, stdout=subprocess.PIPE,
                                    stderr=log, text=True, check=False)
        if result.returncode:
            raise subprocess.CalledProcessError(result.returncode, invocation)
        messages = [json.loads(line) for line in result.stdout.splitlines()]
        binaries = [record["executable"] for record in messages
                    if record.get("reason") == "compiler-artifact"
                    and record["target"]["name"] == "features_warmed"
                    and record.get("executable")]
        if len(binaries) != 1 or before != sources():
            raise RuntimeError("feature build lacks unique executable or frozen sources")
        artifact = snapshot(binaries[0], output / "artifacts", {
            "source_sha256": before, "build_command": invocation,
            "environment": {key: value for key, value in env.items()
                            if key.startswith(("CARGO_", "RUST", "REGEXITY_", "VALGRIND_"))},
        })
        guard.assert_frozen()
    metadata["artifact"] = artifact
    regions = []
    for cell in inventory:
        engines = ["baseline"]
        if cell["reference_status"] in ("parity", "semantic-mismatch"):
            engines.append("reference")
        for engine in engines:
            name = f"{engine}.case{cell['index']:03}"
            home = profile_root / name
            log = output / f"{name}.log"
            invocation = [artifact["path"], f"*::{engine}::case{cell['index']:03}",
                          "--save-summary=json", "--nocapture", "--home", str(home)]
            guard.assert_frozen()
            code, attestation = collect(artifact, invocation, env, log, home)
            guard.assert_frozen()
            regions.append({"index": cell["index"], "engine": engine,
                            "exit_code": code, "attestation": attestation})
            focused.atomic_json(output / "checkpoint.json", regions)
            print(name, code, flush=True)
    metadata["regions"] = regions
    metadata["exit_code"] = 0 if all(row["exit_code"] == 0 for row in regions) else 1
    metadata["source_unchanged"] = before == sources()
    metadata["tools_unchanged"] = artifact["tools"] == focused.tool_fingerprint()
    metadata["executables_sha256"] = {artifact["path"]: artifact["sha256"]}
    records = {}
    for path in sorted(profile_root.rglob("*")):
        if not path.is_file() or ".out" not in path.name:
            continue
        data = path.read_bytes()
        text = data.decode()
        events = re.search(r"^events: (.+)$", text, re.M)
        summary = re.search(r"^summary: (.+)$", text, re.M)
        if not events or not summary:
            continue
        relative = str(path.relative_to(profile_root))
        match = re.search(r"(baseline|reference)[./].*?case(\d+)", relative)
        if not match:
            match = re.search(r"(baseline|reference).*?case(\d+)", relative)
        assert match, relative
        key = (match[1], int(match[2]))
        assert key not in records, (key, relative)
        records[key] = {
            "Ir": int(summary[1].split()[events[1].split().index("Ir")]),
            "profile": relative, "profile_sha256": digest(path),
            "header_sha256": profile_header_sha256(data),
            "command": next(line for line in text.splitlines() if line.startswith("cmd:")),
        }
    cells = []
    original_baselines = {}
    if args.stage != "baseline":
        original_baselines = {
            row["canonical_id"]: row["baseline1f"]
            for row in json.loads(
                (ROOT / "benches/performance_runs/features_warmed/results.json").read_text())
        }
    for original in inventory:
        cell = dict(original)
        index = cell["index"]
        measured = records.get(("baseline", index))
        if args.stage != "baseline":
            cell["baseline1f"] = original_baselines[cell["canonical_id"]]
            cell[args.stage] = measured
        else:
            cell["baseline1f"] = measured
        cell["current_regex"] = records.get(("reference", index))
        cell["final_combined"] = None
        cell["historical_process_subtracted_Ir_not_comparable"] = canonical["counts"][cell["canonical_id"]]
        cell["region_outcomes"] = [row for row in regions if row["index"] == index]
        cell["status"] = ("measured" if measured and all(
            row["exit_code"] == 0 for row in cell["region_outcomes"]) else "measurement-failure")
        cells.append(cell)
    metadata["totals"] = {
        "canonical_source_cells": len(cells),
        "baseline_regions" if args.stage == "baseline" else f"{args.stage}_regions":
            sum(c["baseline1f" if args.stage == "baseline" else args.stage] is not None
                for c in cells),
        "baseline_expected_parity": sum(c["baseline_status"] == "parity" for c in cells),
        "reference_regions": sum(c["current_regex"] is not None for c in cells),
        "reference_parity": sum(c["reference_status"] == "parity" for c in cells),
        "unsupported_semantic": sum(c["reference_status"] == "unsupported-semantic" for c in cells),
        "reference_compile_failure": sum(c["reference_status"] == "compile-failure" for c in cells),
        "reference_semantic_mismatch": sum(c["reference_status"] == "semantic-mismatch" for c in cells),
    }
    (output / "results.json").write_text(json.dumps(cells, indent=2) + "\n")
    (output / "provenance.json").write_text(json.dumps(metadata, indent=2) + "\n")
    assert metadata["exit_code"] == 0, "Gungraun collection failed; inspect retained region logs"
    assert metadata["source_unchanged"], "source changed during collection"
    assert metadata["tools_unchanged"], "tools changed during collection"
    assert metadata["totals"][
        "baseline_regions" if args.stage == "baseline" else f"{args.stage}_regions"] == len(indices)
    guard.assert_frozen()
    assert metadata["totals"]["reference_regions"] == sum(
        c["reference_status"] in ("parity", "semantic-mismatch") for c in cells)
    subprocess.run(
        [sys.executable, str(PACKAGE / "export_inputs.py"), "--output", str(output)],
        cwd=ROOT, env=env, check=True,
    )
    guard.assert_frozen()
    exported = json.loads((output / "results.json").read_text())
    compact_cells = []
    prefix = ("baseline" if args.stage == "baseline" else
              "family_candidate" if args.stage == "candidate" else "final")
    for cell in exported:
        measured = cell["baseline1f" if args.stage == "baseline" else args.stage]
        reference_region = cell["current_regex"]
        parity = ("not_run" if cell["status"] != "measured" else
                  "matched" if cell["reference_status"] == "parity" else
                  "mismatch" if cell["reference_status"] == "semantic-mismatch" else
                  "source_expected_only")
        compact = stage_fields(
            args.stage, cell, measured["Ir"] if measured else None,
            reference_region["Ir"] if reference_region else None, artifact,
            {"regexity": measured, "reference": reference_region}, parity,
        )
        compact.update({
            "id": cell["canonical_id"], "family": "features",
            "iterations": cell["reps"], "comparison_stage": args.stage,
            "baseline_regexity_ir": cell["baseline1f"]["Ir"],
            f"{prefix}_reference_ir": reference_region["Ir"] if reference_region else None,
            f"{prefix}_status": cell["status"], "parity": parity,
            "reference_comparison": cell["reference_status"],
            "parity_evidence": {key: cell[key] for key in (
                "expected", "baseline_answer", "reference_answer",
                "baseline_status", "reference_status")},
        })
        compact_cells.append(compact)
    focused.atomic_json(output / "measurements.json", {
        "schema": "regexity-cell-results-v1", "stage": args.stage,
        "comparison_stage": args.stage, "production_ref": args.production_ref,
        "production_fingerprint": guard.identity["production_fingerprint"],
        "native_source_identity": guard.identity,
        "provenance": json.loads((output / "provenance.json").read_text()),
        "cells": compact_cells, "final_combined": None,
    })
    print(json.dumps(metadata["totals"], indent=2))


if __name__ == "__main__":
    main()
