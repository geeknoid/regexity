#!/usr/bin/env python3
"""Replay exact committed critical recipes and emit a log-free evidence bundle."""

import argparse
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import subprocess


ROOT = Path(__file__).resolve().parents[2]
PIN = "9f558066152f81929e7afebd120091dd76cde956"
WORK = ROOT / "target/combined-critical"
SOURCES = {
    "unicode_count_recipe.py": ("638e7e4", "benches/performance_runs/unicode_count_recipe.py"),
    "unicode_count.json": ("638e7e4", "benches/performance_runs/unicode_count.json"),
    "literal_search_recipe.py": ("caef7db", "crates/regexity/benches/performance_runs/literal_search_recipe.py"),
    "literal_search_count_cases.json": ("caef7db", "crates/regexity/benches/performance_runs/literal_search_count_cases.json"),
    "literal_search.json": ("caef7db", "crates/regexity/benches/performance_runs/literal_search.json"),
    "fixed_segments.py": ("45cdc98", "benches/performance_runs/recipes/fixed_segments.py"),
    "fixed_segments.json": ("45cdc98", "benches/performance_runs/fixed_segments.json"),
}


def sha(data):
    return hashlib.sha256(data).hexdigest()


def load(path):
    return json.loads(path.read_text())


def module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    imported = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(imported)
    return imported


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True).strip()


def compact_cell(directory, operation, before, baseline_valid=True):
    metadata = load(directory / "provenance.json")
    if metadata["exit_code"] != 0 or not metadata["source_unchanged"]:
        raise RuntimeError(f"invalid collected cell {directory}")
    log = (directory / "run.log").read_text()
    name = {"count": "Count", "is_match": "IsMatch", "find": "Find"}[operation]
    parity = sorted(set(line for line in log.splitlines()
                        if line.startswith(f"FOCUSED_PARITY {name} ")))
    if not parity or "FOCUSED_SPANS" not in log:
        raise RuntimeError(f"missing parity evidence {directory}")
    counts = {}
    profiles = {}
    for record in load(directory / "instructions.json"):
        profile = directory / "gungraun" / record["profile"]
        if profile.parent.name.split(".", 1)[1] != operation:
            continue
        engine = profile.parent.name.split(".", 1)[0]
        lines = profile.read_text().splitlines()
        events = next(line.split()[1:] for line in lines if line.startswith("events:"))
        totals = next(line.split()[1:] for line in lines if line.startswith("summary:"))
        if int(totals[events.index("Ir")]) != record["Ir"]:
            raise RuntimeError("raw profile disagrees with extracted count")
        counts[engine] = record["Ir"]
        profiles[engine] = {
            "path": str(profile.relative_to(ROOT)),
            "sha256": sha(profile.read_bytes()),
        }
    if set(counts) != {"regexity", "reference"}:
        raise RuntimeError("missing paired engine")
    if operation == "count":
        answer = re.fullmatch(r"FOCUSED_PARITY Count regexity=(\d+) reference=(\d+)", parity[0])
        if answer is None or answer[1] != answer[2]:
            raise RuntimeError("missing numeric Count parity")
    return {
        "operation": operation,
        "input_bytes": metadata["input_bytes"],
        "input_sha256": metadata["input_sha256"],
        "pattern": metadata["pattern"],
        "regexity_Ir": counts["regexity"],
        "reference_Ir": counts["reference"],
        "baseline_valid": baseline_valid,
        "baseline_Ir": before if baseline_valid else None,
        "candidate_over_baseline": counts["regexity"] / before if baseline_valid else None,
        "candidate_over_reference": counts["regexity"] / counts["reference"],
        "parity": parity,
        "ordered_spans_equal": True,
        "source_unchanged": True,
        "source_map_sha256": sha(json.dumps(metadata["source_sha256"], sort_keys=True).encode()),
        "executable_sha256": metadata["executables"],
        "raw_profiles": profiles,
        "provenance_path": str((directory / "provenance.json").relative_to(ROOT)),
        "provenance_sha256": sha((directory / "provenance.json").read_bytes()),
    }


def critical():
    if git("rev-parse", "HEAD") != PIN:
        raise RuntimeError("critical replay requires the exact authorized final HEAD")
    subprocess.run(["git", "diff", "--exit-code", "HEAD"], cwd=ROOT, check=True)
    env = dict(os.environ)
    env["RUSTC_WRAPPER"] = ""
    env["PATH"] = str(ROOT / "target/measurement-tools/installed/bin") + ":" + env["PATH"]
    env["TMPDIR"] = str(ROOT / "target/p20/tmp")
    env["GUNGRAUN_PARALLEL"] = "2"
    recipes = WORK / "recipes"
    recipes.mkdir(parents=True, exist_ok=True)
    for filename, (commit, path) in SOURCES.items():
        data = subprocess.check_output(["git", "show", f"{commit}:{path}"], cwd=ROOT)
        (recipes / filename).write_bytes(data)
    unicode = module("unicode_recipe", recipes / "unicode_count_recipe.py")
    unicode.ROOT = ROOT
    unicode.ARTIFACTS = ROOT / "target/unicode-count"
    literal = module("literal_recipe", recipes / "literal_search_recipe.py")
    structural = module("structural_recipe", recipes / "fixed_segments.py")
    unicode_baseline = load(recipes / "unicode_count.json")
    literal_baseline = load(recipes / "literal_search.json")
    structural_baseline = load(recipes / "fixed_segments.json")
    cases = []
    corpus = unicode.generate()
    for case in corpus["inputs"]:
        if case["encoding"] != "ascii" or case["bytes"] not in (31, 65536):
            continue
        before = next(row for row in unicode_baseline["stages"]["baseline"]["cases"]
                      if row["pattern_id"] == "word_colon_choice" and row["regime"] == case["id"])
        cases.append(("unicode", case["id"], unicode.PATTERNS["word_colon_choice"],
                      (ROOT / case["path"]).read_bytes(), {"count": before["raw_ir_regexity"]},
                      {"count": True}, before["input_sha256"]))
    for case in load(recipes / "literal_search_count_cases.json")["cases"]:
        if case["id"] not in ("few3_tiny_dense", "few3_long_dense", "few3_long_miss", "few3_long_late"):
            continue
        before = next(row for row in literal_baseline["count_followup"]["cases"]
                      if row["id"] == case["id"])
        cases.append(("few_literals", case["id"], case["pattern"], literal.materialize(case),
                      {"count": before["baseline"]["regexity_ir"]}, {"count": True},
                      before["input_sha256"]))
    for name, width, repeats, separator, regime in (
        ("slash_k1_m1", 1, 1, "/", "tiny_valid"),
        ("colon_k4_m3", 4, 3, ":", "sparse_late"),
    ):
        before = structural_baseline["measurements"]["before"][f"{name}/{regime}"]
        text = structural.workloads(width, repeats, separator)[regime]
        pattern = f"(?:[A-F0-9]{{{width}}}{separator}){{{repeats}}}[A-F0-9]{{{width}}}"
        counts = {op: row.get("regexity_ir") for op, row in before["operations"].items()}
        valid = {op: row["parity"] == "pass" for op, row in before["operations"].items()}
        cases.append(("fixed_segments", f"{name}/{regime}", pattern, text.encode(),
                      counts, valid, before["input_sha256"]))
    report = {
        "source_pin": PIN,
        "measurement": "Actual warmed Gungraun function Ir; setup excluded; no subtraction.",
        "recipe_fingerprints": {path.name: sha(path.read_bytes()) for path in recipes.iterdir()
                                if path.is_file()},
        "cases": [],
    }
    destination = ROOT / "benches/performance_runs/combined_critical.json"
    for family, name, pattern, data, before, valid, expected_hash in cases:
        if sha(data) != expected_hash:
            raise RuntimeError(f"recipe differs from preserved baseline: {name}")
        directory = WORK / family / name
        directory.mkdir(parents=True, exist_ok=True)
        haystack = directory / "haystack.txt"
        haystack.write_bytes(data)
        output = directory / "measurement"
        if not (output / "instructions.json").exists():
            subprocess.run([
                "python3", "tools/focused-instructions/run.py",
                "--pattern", pattern, "--haystack", str(haystack), "--regime", name,
                "--output", str(output), "--target-dir", str(ROOT / "target/p20-build"),
                "--operations", *before,
            ], cwd=ROOT, env=env, check=True)
        for operation in before:
            row = compact_cell(output, operation, before[operation], valid[operation])
            row.update(family=family, case=name)
            report["cases"].append(row)
            print(family, name, operation, row["regexity_Ir"], row["reference_Ir"], flush=True)
        destination.write_text(json.dumps(report, indent=2) + "\n")
    if len(report["cases"]) != 14:
        raise RuntimeError("expected four Unicode, four Few and six structural paired cells")


def summarize():
    directory = ROOT / "benches/performance_runs"
    p20_path = directory / "p20_gungraun.json"
    onepass_path = directory / "onepass_start_scan_composed.json"
    critical_path = directory / "combined_critical.json"
    p20 = load(p20_path)
    onepass = load(onepass_path)
    extra = load(critical_path)
    final_metadata = load(ROOT / next(
        row["provenance"] for row in p20["cells"] if row["source"].startswith("combined")
    ))
    recipes = WORK / "recipes"
    unicode_baseline = load(recipes / "unicode_count.json")
    literal_baseline = load(recipes / "literal_search.json")
    structural_baseline = load(recipes / "fixed_segments.json")
    literal_cases = load(recipes / "literal_search_count_cases.json")["cases"]
    for row in extra["cases"]:
        if row["family"] == "unicode":
            before = next(item for item in unicode_baseline["stages"]["baseline"]["cases"]
                          if item["pattern_id"] == "word_colon_choice" and item["regime"] == row["case"])
            row["baseline_reference_Ir"] = before["raw_ir_reference"]
            token = b"ab:cd "
            repetitions = 1 if "sparse" in row["case"] else row["input_bytes"] // len(token)
            row["recipe"] = {
                "token_hex": token.hex(), "token_repetitions": repetitions,
                "leading_ascii_spaces": row["input_bytes"] - len(token) * repetitions,
            }
        elif row["family"] == "few_literals":
            before = next(item for item in literal_baseline["count_followup"]["cases"]
                          if item["id"] == row["case"])
            row["baseline_reference_Ir"] = before["baseline"]["reference_ir"]
            case = next(item for item in literal_cases if item["id"] == row["case"])
            row["recipe"] = {key: case[key] for key in ("bytes", "seed", "suffix")}
        elif row["family"] == "fixed_segments":
            before = structural_baseline["measurements"]["before"][row["case"]]
            row["baseline_reference_Ir"] = before["operations"][row["operation"]].get("regex_ir")
            row["recipe"] = (
                {"width": 1, "repeats": 1, "separator": "/", "regime": "tiny_valid"}
                if row["case"].startswith("slash") else
                {"width": 4, "repeats": 3, "separator": ":", "regime": "sparse_late"}
            )
            row["recipe"]["field_generator"] = "A09FC3E6[(field_index + position) % 8]"
            row["recipe"]["prefix_token"] = "qz!~"
            row["recipe"]["prefix_repetitions"] = 8192 if row["recipe"]["regime"] == "sparse_late" else 0
        else:
            raise RuntimeError("unknown critical family")
        old_reference = row["baseline_reference_Ir"]
        row["reference_drift_Ir"] = row["reference_Ir"] - old_reference if old_reference is not None else None
    critical_path.write_text(json.dumps(extra, indent=2) + "\n")
    cells = []
    groups = {}
    for row in p20["cells"]:
        source = row["source"]
        if source.startswith("original"):
            group = "original"
        elif source.startswith("runtime"):
            group = "runtime863e004"
        elif source.startswith("frontier"):
            group = "frontiercbb2d86"
        elif source.startswith("combined"):
            group = "combined9f55806"
        elif source.startswith("classrun1fb"):
            group = "classrun1fb53f0"
        else:
            group = "integratedf937495"
        key = group, row["regime"], row["operation"]
        current = {
            "source": group, "regime": row["regime"], "operation": row["operation"],
            "input_sha256": row["input_sha256"],
            "regexity_Ir": row["regexity_Ir"], "reference_Ir": row["regex_Ir"],
        }
        evidence = {}
        if "raw" in row:
            evidence["raw_profile_sha256"] = {
                engine: profile["profile_sha256"] for engine, profile in row["raw"].items()
            }
        if "provenance" in row:
            metadata = load(ROOT / row["provenance"])
            evidence["source_map_sha256"] = sha(json.dumps(
                metadata["source_sha256"], sort_keys=True).encode())
            evidence["executable_sha256"] = metadata["executables"]
        if key in groups:
            if any(groups[key][field] != value for field, value in current.items()):
                raise RuntimeError("duplicate P20 cells disagree")
            groups[key].update(evidence)
            continue
        current.update(evidence)
        groups[key] = current
        cells.append(current)
    onepass_cells = []
    capture_corpus = load(directory / "capture_replay.json")["corpus"]
    samples = {pattern["id"]: pattern["sample"] for pattern in capture_corpus["patterns"]}
    for case in onepass["cases"]:
        if case["provenance"]["matcher_commit"] != PIN:
            raise RuntimeError("onepass report does not belong to final source")
        for operation, metrics in case["comparisons"].items():
            onepass_cells.append({
                "case": case["id"], "pattern": case["pattern"], "operation": operation,
                "input_sha256": case["provenance"]["input_sha256"],
                "input_bytes": case["provenance"]["input_bytes"],
                "baseline_Ir": metrics["baseline"]["regexity"],
                "baseline_reference_Ir": metrics["baseline"]["reference"],
                "regexity_Ir": metrics["candidate"]["regexity"],
                "reference_Ir": metrics["candidate"]["reference"],
                "candidate_over_baseline": metrics["candidate_over_baseline"],
                "source_unchanged": case["provenance"]["source_unchanged"],
                "source_map_sha256": sha(json.dumps(
                    case["provenance"]["source_sha256"], sort_keys=True).encode()),
                "profile_sha256": {
                    path: digest for path, digest in case["profile_sha256"].items()
                    if f".{operation}." in path
                },
                "recipe": {
                    "sample": samples[case["id"].rsplit("-", 2)[0]],
                    "nominal_length": int(case["id"].rsplit("-", 2)[1]),
                    "regime": case["id"].rsplit("-", 2)[2],
                    "construction": "late: '~' padding then sample; miss: '~' padding; dense: (sample+'~') repeated floor(length/(len(sample)+1)) times",
                },
            })
    report = {
        "schema": "regexity-combined-evidence-v1",
        "source_pin": PIN,
        "final_source_sha256": final_metadata["source_sha256"],
        "measurement": "Actual warmed Gungraun 0.19.4 / Valgrind 3.26.0 library Ir; no subtraction.",
        "source_reports": {
            path.name: {"sha256": sha(path.read_bytes()), "path": str(path.relative_to(ROOT))}
            for path in (p20_path, onepass_path, critical_path)
        },
        "source_trees": {
            name: {crate: git("rev-parse", f"{pin}:crates/{crate}")
                   for crate in ("regexity", "regexity_macros", "regexity_macros_impl")}
            for name, pin in {
                "original": "acc7ef2", "runtime863e004": "863e004",
                "frontiercbb2d86": "cbb2d86", "classrun1fb53f0": "1fb53f0",
                "integratedf937495": "f937495", "combined9f55806": PIN,
            }.items()
        },
        "recipes": {
            "p20": "benches/performance_runs/p20_measure.py",
            "onepass": "benches/performance_runs/onepass_start_recipe.py",
            "critical": "benches/performance_runs/combined_validation.py --critical",
        },
        "historical_diagnostic_not_acceptance": {
            "method": "Cold process Callgrind with paired empty-process subtraction",
            "regexity_count_Ir": 27843500,
            "reference_count_Ir": 5346846,
            "eligible_for_acceptance": False,
        },
        "harness": {
            "commit": "b8b0f4f433d17837f107f612aa81714a7fd57f76",
            "lock_sha256": sha((ROOT / "tools/focused-instructions/Cargo.lock").read_bytes()),
            "operations": "One public call; IsMatch, Find, Captures, Count measured separately.",
            "iterations": 1,
        },
        "p20": {
            "final_assessment": p20["final_measurement"], "cells": cells,
            "final_dense_count_top_self": [
                {"regime": row["regime"], "symbols": row["raw"]["regexity"]["top_self"]}
                for row in p20["cells"]
                if row["source"].startswith("combined") and row["regime"].endswith("-dense")
                and row["operation"] == "count"
            ],
        },
        "onepass": {
            "cells": onepass_cells,
            "original_regressions": sum(row["candidate_over_baseline"] > 1 for row in onepass_cells),
            "reference_losses": sum(row["regexity_Ir"] > row["reference_Ir"] for row in onepass_cells),
        },
        "critical": extra,
        "limits": [
            "Count P20 acceptance is NOT met; dense final Count remains 4.37-4.86x slower than regex.",
            "Onepass has eight measured dense original-baseline regressions, despite winning all24 reference comparisons.",
            "Structural colon Count had invalid original semantics; no baseline speedup is credited.",
            "Bounded native public-route evidence; not every pattern, forced backend, platform or cold-start regime.",
            "Raw logs/source copies are deliberately omitted; full private reports and profile hashes identify evidence.",
        ],
        "critical_recipe_sources": {
            filename: {"commit": git("rev-parse", commit), "path": path,
                       "sha256": sha((recipes / filename).read_bytes())}
            for filename, (commit, path) in SOURCES.items()
        },
    }
    (directory / "project_summary.json").write_text(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--critical", action="store_true")
    parser.add_argument("--summary", action="store_true")
    args = parser.parse_args()
    if args.critical:
        critical()
    elif args.summary:
        summarize()
    else:
        parser.error("choose --critical or --summary")
