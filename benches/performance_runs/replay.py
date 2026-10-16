#!/usr/bin/env python3
"""Replay the compact delivered evidence without private reports or git history.

--generate-only checks applicable source hashes and all selected input recipes,
then writes inputs and a manifest without invoking Rust or measurement tools.
Measurement requires gungraun-runner 0.19.4 and Valgrind on PATH. New results go
under --work; the historical evidence reports are never overwritten.
"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

import p20_measure
from combined_validation import compact_cell


ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
NFA = "crates/regexity/src/helpers/nfa.rs"
# Original 9f55806 bytes preceding the final, test-only module.
NFA_PRODUCTION_SHA256 = "60f473b60f571721557a016b79ddab8ff55aeba4d6b0660e4409df676fb7abe1"


def sha(data):
    return hashlib.sha256(data).hexdigest()


def load(path):
    return json.loads(path.read_text())


def applicable(path):
    if path in ("Cargo.toml", "Cargo.lock", ".cargo/config.toml"):
        return True
    parts = Path(path).parts
    if len(parts) > 2 and parts[0] == "crates" and parts[1] in (
        "regexity", "regexity_macros", "regexity_macros_impl"
    ):
        return parts[2] in ("Cargo.toml", "build.rs") or (
            parts[2] == "src" and path.endswith(".rs")
        )
    return path.startswith("tools/focused-instructions/") and Path(path).suffix in (
        ".rs", ".py", ".toml", ".lock"
    ) and not any(part in ("target", "results", "__pycache__") for part in parts)


def check_sources(summary):
    expected = {path: digest for path, digest in summary["final_source_sha256"].items()
                if applicable(path)}
    current = {path for path in expected if (ROOT / path).is_file()}
    for crate in ("regexity", "regexity_macros", "regexity_macros_impl"):
        current.update(str(path.relative_to(ROOT))
                       for path in (ROOT / "crates" / crate).iterdir()
                       if path.is_file() and applicable(str(path.relative_to(ROOT))))
        current.update(str(path.relative_to(ROOT))
                       for path in (ROOT / "crates" / crate / "src").rglob("*.rs"))
    current.update(str(path.relative_to(ROOT))
                   for path in (ROOT / "tools/focused-instructions").rglob("*")
                   if path.is_file() and applicable(str(path.relative_to(ROOT))))
    if current != set(expected):
        raise RuntimeError(f"source file set differs: {sorted(current ^ set(expected))}")
    actual = {}
    for path, digest in expected.items():
        data = (ROOT / path).read_bytes()
        actual[path] = sha(data)
        if actual[path] == digest:
            continue
        if path == NFA:
            production, marker, tests = data.partition(b"#[cfg(test)]\nmod tests {")
            if marker and tests.rstrip().endswith(b"}") and sha(production) == NFA_PRODUCTION_SHA256:
                continue
        raise RuntimeError(f"source differs from historical measurement: {path}")
    return actual


def materialize(family, recipe):
    if family == "unicode":
        return (b" " * recipe["leading_ascii_spaces"]
                + bytes.fromhex(recipe["token_hex"]) * recipe["token_repetitions"])
    if family == "few_literals":
        suffix = recipe["suffix"].encode()
        seed = recipe["seed"].encode()
        length = recipe["bytes"] - len(suffix)
        return (seed * ((length + len(seed) - 1) // len(seed)))[:length] + suffix
    if family == "fixed_segments":
        fields = ["".join("A09FC3E6"[(index + position) % 8]
                          for position in range(recipe["width"]))
                  for index in range(recipe["repeats"] + 1)]
        return (recipe["prefix_token"] * recipe["prefix_repetitions"]
                + "!" + recipe["separator"].join(fields) + "!").encode()
    if family == "onepass":
        sample = recipe["sample"]
        length = recipe["nominal_length"]
        regime = recipe["regime"]
        if regime == "late":
            return ("~" * (length - len(sample)) + sample).encode()
        if regime == "miss":
            return ("~" * length).encode()
        if regime == "dense":
            return ((sample + "~") * (length // (len(sample) + 1))).encode()
    raise ValueError(f"unsupported recipe: {family}/{recipe}")


def cells(summary, baseline):
    corpus = dict(p20_measure.corpora())
    p20_baseline = {(row["regime"], row["operation"]): row
                    for row in summary["p20"]["cells"] if row["source"] == "original"}
    for row in summary["p20"]["cells"]:
        if row["source"] != "combined9f55806":
            continue
        before = p20_baseline[row["regime"], row["operation"]]
        if before["input_sha256"] != row["input_sha256"]:
            raise RuntimeError(f"P20 baseline input differs: {row['regime']}")
        yield {
            **row, "family": "p20", "case": row["regime"],
            "pattern": p20_measure.PATTERN,
            "baseline_Ir": before["regexity_Ir"],
            "baseline_reference_Ir": before["reference_Ir"],
        }, corpus[row["regime"]]
    originals = {row["id"]: row for row in baseline["cases"]}
    patterns = {row["id"]: row for row in baseline["corpus"]["patterns"]}
    for row in summary["onepass"]["cells"]:
        original = originals[row["case"]]
        pattern_id = row["case"].rsplit("-", 2)[0]
        pattern = patterns[pattern_id]
        pair = original["Ir"][row["operation"]]
        if (original["input_sha256"] != row["input_sha256"]
                or pair["regexity"] != row["baseline_Ir"]
                or pair["reference"] != row["baseline_reference_Ir"]
                or pattern["pattern"] != row["pattern"]
                or pattern["sample"] != row["recipe"]["sample"]):
            raise RuntimeError(f"original baseline disagrees: {row['case']}")
        yield {**row, "family": "onepass"}, materialize("onepass", row["recipe"])
    for row in summary["critical"]["cases"]:
        yield row, materialize(row["family"], row["recipe"])


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--family", choices=("all", "p20", "onepass", "critical"), default="all")
    parser.add_argument("--generate-only", action="store_true")
    parser.add_argument("--work", type=Path, default=ROOT / "target/performance-replay")
    parser.add_argument("--output", type=Path, help="new result report (default: WORK/replay.json)")
    args = parser.parse_args(argv)
    work = args.work.resolve()
    output = args.output.resolve() if args.output else work / "replay.json"
    if not work.is_relative_to(ROOT) or not output.is_relative_to(ROOT):
        parser.error("work and output must be inside the repository")
    if output.is_relative_to(HERE) or work.is_relative_to(HERE):
        parser.error("replay outputs must be outside the historical evidence directory")
    summary_path = HERE / "project_summary.json"
    summary = load(summary_path)
    baseline_path = HERE / "onepass_baseline_compact.json"
    baseline = load(baseline_path)
    fingerprints = check_sources(summary)
    groups = {}
    selected = []
    for row, data in cells(summary, baseline):
        if args.family not in ("all", row["family"]) and not (
            args.family == "critical" and row["family"] in ("unicode", "few_literals", "fixed_segments")
        ):
            continue
        data.decode("utf-8")
        if sha(data) != row["input_sha256"] or (
            "input_bytes" in row and len(data) != row["input_bytes"]
        ):
            raise RuntimeError(f"input differs from preserved evidence: {row['case']}")
        selected.append(row)
        key = row["family"], row["case"]
        group = groups.setdefault(key, {"data": data, "pattern": row["pattern"], "cells": []})
        if group["data"] != data or group["pattern"] != row["pattern"]:
            raise RuntimeError(f"conflicting recipes: {key}")
        group["cells"].append(row)
    required = {"all": 70, "p20": 32, "onepass": 24, "critical": 14}[args.family]
    if len(selected) != required:
        raise RuntimeError(f"expected {required} cells, found {len(selected)}")
    manifest = {
        "schema": "compact-evidence-replay-v1",
        "historical_source_pin": summary["source_pin"],
        "source_sha256": fingerprints,
        "historical_summary_sha256": sha(summary_path.read_bytes()),
        "onepass_baseline_subset_sha256": sha(baseline_path.read_bytes()),
        "original_onepass_report": baseline["source_report"],
        "mode": "inputs_only" if args.generate_only else "measurement",
        "status": "in_progress",
        "cells": selected, "measurements": [],
    }
    # Validate every recipe before writing any input or starting a measurement.
    for (family, name), group in groups.items():
        directory = work / family / name
        directory.mkdir(parents=True, exist_ok=True)
        haystack = directory / "haystack.txt"
        haystack.write_bytes(group["data"])
        if args.generate_only:
            continue
        measurement = directory / "measurement"
        operations = list(dict.fromkeys(row["operation"] for row in group["cells"]))
        subprocess.run([
            sys.executable, str(ROOT / "tools/focused-instructions/run.py"),
            "--pattern", group["pattern"], "--haystack", str(haystack),
            "--regime", name, "--output", str(measurement),
            "--target-dir", str(ROOT / "target/performance-replay-build"),
            "--operations", *operations,
        ], cwd=ROOT, env=os.environ.copy(), check=True)
        metadata = load(measurement / "provenance.json")
        if metadata["input_sha256"] != sha(group["data"]) or check_sources(summary) != fingerprints:
            raise RuntimeError("input or applicable source changed during replay")
        for row in group["cells"]:
            valid = row.get("baseline_valid", row.get("baseline_Ir") is not None)
            result = compact_cell(measurement, row["operation"], row.get("baseline_Ir"), valid)
            result.update(family=family, case=name, historical_regexity_Ir=row["regexity_Ir"],
                          historical_reference_Ir=row["reference_Ir"])
            manifest["measurements"].append(result)
        output.parent.mkdir(parents=True, exist_ok=True)
        manifest["status"] = "complete"
        output.write_text(json.dumps(manifest, indent=2) + "\n")
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(json.dumps(manifest, indent=2) + "\n")
    print(f"{len(groups)} inputs / {len(selected)} paired cells: {output}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
