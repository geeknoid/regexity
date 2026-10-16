#!/usr/bin/env python3
"""Replay the recovered DFA owner slice using the original native harnesses."""

import argparse
import gzip
import json
import os
from pathlib import Path
import subprocess
import sys
from types import SimpleNamespace

from family_replay import ROOT, compact_result, materialize, save, sha
import p12_replay
from native_source import (
    FrozenSource, NativeBuildFailure, NativeProfileFailure, add_stage_arguments,
    configure_stage, production_fingerprint, require_committed_source,
)

HERE = Path(__file__).resolve().parent
OWNER = HERE / "loss_owners/01a14303-622e-7139-90e6-2390772406d4.json.gz"
PIN = p12_replay.PIN


def checkpoint(path, report):
    save(path, report)
    subprocess.run(["git", "add", str(path.relative_to(ROOT))], cwd=ROOT, check=True)
    subprocess.run(
        ["git", "commit", "--allow-empty", "-m", f"Checkpoint native DFA {report['scope']} replay",
         "-m", "Co-authored-by: Copilot <223556219+Copilot@users.noreply.github.com>"],
        cwd=ROOT, check=True,
    )


def metadata(scope, args):
    return {
        "schema": "regexity-dfa-owner-replay-v2", "scope": scope, "stage": args.stage,
        "matcher_commit": args.production_ref,
        "expected_source_fingerprint": args.expected_source_fingerprint,
        "approved_combined_source_ref": args.approved_combined_source_ref,
        "reproducer_commit": subprocess.check_output(
            ["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
        "collector_sha256": sha(Path(__file__).read_bytes()),
        "baseline_production_pin": PIN,
        "measurement": "actual warmed Gungraun named-region Ir; no subtraction",
        "valgrind_source_sha256": sha(
            (ROOT / "target/tools/valgrind-3.26.0.tar.bz2").read_bytes()),
        "cells": [],
    }


def record_counters(cell, args, ours, reference):
    prefix = ("baseline" if args.stage == "baseline"
              else "family_candidate" if args.stage == "candidate" else "final")
    cell[prefix + "_regexity_ir"] = ours
    cell["current_regex_ir" if args.stage == "baseline" else prefix + "_reference_ir"] = reference
    if args.stage != "final":
        cell["final_regexity_ir"] = None
    cell["reference_comparison"] = "win" if ours < reference else "loss" if ours > reference else "tie"


def p12(owner, output, args):
    originals = {cell["id"]: cell for cell in owner["cells"] if cell["native_contract"]
                 and (args.native_family is None
                      or cell["native_contract"]["name"] == args.native_family)}
    if not originals:
        raise ValueError("requested native family has no assigned canonical cases")
    native = [cell for shard in range(3) for cell in p12_replay.inventory(shard)
              if cell["id"] in originals]
    assert {cell["id"] for cell in native} == originals.keys()
    report = metadata("p12", args)
    report["explicit_native_family_filter"] = args.native_family
    for family in sorted({cell["native_family"] for cell in native}):
        cells = [cell for cell in native if cell["native_family"] == family]
        partial = metadata("p12", args)
        partial["cells"] = cells
        temporary = ROOT / "target/recovery" / f"p12-{output.stem}-{family}.json"
        native_args = SimpleNamespace(**vars(args))
        native_args.shard = f"owner-{output.stem}"
        native_args.output = temporary
        native_args.work = ROOT / "target/recovery/p12" / output.stem
        native_args.resume = False
        p12_replay.execute(native_args, partial)
        for cell in cells:
            original = originals[cell["id"]]
            cell["baseline_regexity_ir"] = original["baseline_regexity_ir"]
            cell["baseline_current_regex_ir"] = original["current_regex_ir"]
            cell["diagnostic_kind"] = original["diagnostic_kind"]
            cell["baseline_source_report"] = original["source_report"]
        report["cells"].extend(cells)
        report.setdefault("groups", {})[family] = {
            key: value for key, value in partial.items() if key != "cells"
        }
        checkpoint(output, report)
    assert len(report["cells"]) == len(originals)


def focused(owner, output, args):
    previous = json.loads((HERE / "dfa_capture_integrated_results.json").read_text())
    cells = [dict(cell) for cell in previous["cells"]
             if cell["operation"] == "count" and cell["reference_comparison"] == "regressed"]
    assert len(cells) == 17
    cells.extend(dict(cell) for cell in owner["cells"] if cell["id"].startswith("stress/"))
    inputs = dict(owner["inputs"], **previous["inputs"])
    report = metadata("count-and-stress", args)
    artifacts = {}
    for original in cells:
        cell = dict(original)
        cell.setdefault("baseline_current_regex_ir", cell.get("current_regex_ir"))
        cell["previous_candidate"] = {
            key: cell.get(key) for key in ("final_regexity_ir", "current_regex_ir", "candidate_provenance")
        }
        cell.update(final_regexity_ir=None, current_regex_ir=None, parity=None, status="pending")
        data = materialize(inputs[cell["input_recipe_ref"]])
        assert sha(data) == cell["input_sha256"]
        directory = ROOT / "target/recovery/focused" / output.stem / sha(cell["id"].encode())[:16]
        directory.parent.mkdir(parents=True, exist_ok=True)
        haystack = directory.with_suffix(".txt")
        haystack.write_bytes(data)
        command = [
            sys.executable, str(ROOT / "tools/focused-instructions/run.py"),
            "--pattern", cell["pattern"], "--haystack", str(haystack),
            "--regime", cell["regime"], "--operations", cell["operation"],
            "--iterations", str(cell["iterations"]), "--output", str(directory),
            "--target-dir", str(ROOT / "target/recovery-focused-build"),
        ]
        if cell["pattern"] in artifacts:
            command.extend(["--compiled-artifact", str(artifacts[cell["pattern"]])])
        log = directory.with_suffix(".log")
        with log.open("w") as stream:
            result = subprocess.run(command, cwd=ROOT, stdout=stream, stderr=subprocess.STDOUT)
        cell["collection_exit_code"] = result.returncode
        if result.returncode:
            cell.update(status="semantic_or_collection_failure", diagnostic=log.read_text()[-4000:])
        else:
            counters, parity, provenance = compact_result(directory, cell["operation"])
            native = json.loads((directory / "provenance.json").read_text())
            if not native["executable_unchanged"] or not native["profile_executable_verified"]:
                raise ValueError("focused measurement lacks verified immutable executable provenance")
            require_committed_source(args.production_ref)
            if production_fingerprint() != args.expected_source_fingerprint:
                raise ValueError("focused production source differs from the frozen candidate")
            cell.update(status="measured", parity="matched", parity_evidence=parity,
                        candidate_provenance=provenance, immutable_native_provenance=native)
            record_counters(cell, args, counters["regexity"], counters["reference"])
            artifacts[cell["pattern"]] = directory / "artifact.json"
        report["cells"].append(cell)
        report["inputs"] = inputs
        checkpoint(output, report)


def features(owner, output, args):
    cells = [dict(cell) for cell in owner["cells"] if cell["id"].startswith("features/")]
    assert len(cells) == 5
    baseline_path = HERE / "features_warmed/measurements.json"
    baseline = json.loads(baseline_path.read_text())
    extension_id = "features/features/feature/dfa/wide-alternation-boundary"
    extension = next(cell for cell in baseline["cells"] if cell["id"] == extension_id)
    cells.append(dict(extension, ownership="explicit_supervisor_extension"))
    inventory = json.loads((HERE / "features_warmed/inventory.json").read_text())
    inventory = {cell["canonical_id"]: cell for cell in inventory}
    report = metadata("features", args)
    report["extension_baseline"] = {
        "source": str(baseline_path.relative_to(ROOT)),
        "sha256": sha(baseline_path.read_bytes()),
        "baseline_matcher_commit": baseline["baseline_matcher_commit"],
        "provenance": baseline["provenance"],
        "canonical_ids": [extension_id],
    }
    env = os.environ.copy()
    env["CARGO_TARGET_DIR"] = str(ROOT / "target/recovery-features-build")
    env["FEATURES_REQUIRE_PARITY"] = "1"
    package = ROOT / "tools/features-warmed"
    guard = FrozenSource(
        args, args.production_ref, package, env,
        extra=(Path(__file__), OWNER, baseline_path, HERE / "features_warmed/inventory.json",
               ROOT / "crates/regexity/benches/feature_cases.rs",
               ROOT / "crates/regexity/benches/corpus.rs"),
    )
    report["native_source_identity"] = guard.identity
    command = ["cargo", "bench", "--locked", "--manifest-path",
               str(package / "Cargo.toml"), "--bench", "features_warmed", "--no-run"]
    directory = ROOT / "target/recovery/features" / output.stem
    try:
        binary, executable = guard.build(
            command, env, directory, "features_warmed",
            {"canonical_ids": [cell["id"] for cell in cells],
             "native_features": [inventory[cell["id"]] for cell in cells],
             "FEATURES_REQUIRE_PARITY": "1"},
        )
    except NativeBuildFailure:
        report["compile_diagnostic"] = (directory / "features_warmed-build.log").read_text()[-4000:]
        report["status"] = "native_compile_failure"
        report["cells"] = [dict(cell, status="compile_failure", final_regexity_ir=None) for cell in cells]
        checkpoint(output, report)
        raise
    report["executable_record"] = executable
    report["lock_sha256"] = sha((ROOT / "tools/features-warmed/Cargo.lock").read_bytes())
    for cell in cells:
        source = inventory[cell["id"]]
        data = materialize(source["input_recipe"])
        if sha(data) != source["input_sha256"] or len(data) != source["input_bytes"]:
            raise ValueError("native feature input recipe differs from its canonical input")
        cell.setdefault("baseline_current_regex_ir", cell.get("current_regex_ir"))
        cell.update(native_feature=source, final_regexity_ir=None, current_regex_ir=None,
                   status="pending")
        profiles = {}
        failures = {}
        for engine in ("baseline", "reference"):
            home = directory / str(source["index"]) / engine
            home.parent.mkdir(parents=True, exist_ok=True)
            log = home.with_suffix(".log")
            try:
                guard.profile(binary, executable, env, home, log,
                             f"*::{engine}::case{source['index']:03}")
            except NativeProfileFailure as error:
                failures[engine] = {"exit_code": error.returncode, "diagnostic": log.read_text()[-4000:]}
            raw = p12_replay.raw_instructions(home)
            guard.verify_profiles({str(index): profile for index, profile in enumerate(raw)}, executable)
            if len(raw) != 1:
                failures.setdefault(engine, {})["raw_profile_count"] = len(raw)
            else:
                profiles[engine] = raw[0]
        cell.update(profiles=profiles, executable_record=executable)
        if failures:
            cell.update(status="semantic_or_collection_failure", engine_failures=failures)
        else:
            cell.update(status="measured", parity="native_setup_expected_answers_checked")
            record_counters(cell, args, profiles["baseline"]["Ir"], profiles["reference"]["Ir"])
        report["cells"].append(cell)
        checkpoint(output, report)
    guard.assert_frozen()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("scope", choices=("p12", "focused", "features"))
    parser.add_argument("--output", type=Path, required=True)
    add_stage_arguments(parser)
    parser.set_defaults(stage="candidate")
    parser.add_argument("--target-dir", type=Path, default=ROOT / "target/recovery-native-build")
    parser.add_argument("--native-family", help="explicit P12-only diagnostic family subset")
    args = parser.parse_args()
    if args.native_family and args.scope != "p12":
        parser.error("--native-family is only valid for the native P12 scope")
    if not args.output.resolve().is_relative_to(ROOT):
        parser.error("output must remain inside the repository")
    if args.output.exists():
        parser.error("use a fresh output path so earlier failures and counters remain intact")
    os.environ.update(RUSTC_WRAPPER="", REGEXITY_MUTANTS="1", CARGO_BUILD_JOBS="1")
    os.environ["PATH"] = str(ROOT / "target/tools/installed/bin") + os.pathsep + os.environ["PATH"]
    reference = configure_stage(parser, args)
    if reference is None:
        return
    args.production_ref = reference
    args.expected_source_fingerprint = production_fingerprint()
    owner = json.loads(gzip.decompress(OWNER.read_bytes()))
    {"p12": p12, "focused": focused, "features": features}[args.scope](owner, args.output.resolve(), args)


if __name__ == "__main__":
    main()
