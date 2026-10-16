#!/usr/bin/env python3
"""Persist generated P20 evidence and aggregate only measured paired cells."""

import argparse
import gzip
import hashlib
import json
import re
import shutil
import subprocess
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
REPORT = ROOT / "benches/performance_runs/p20_gungraun.json"
PROFILES = ROOT / "benches/performance_runs/p20_profiles"


def collect(label):
    base = ROOT / "target" / "p20" / label
    cells = []
    for provenance in sorted(base.glob("*/provenance.json")):
        metadata = json.loads(provenance.read_text())
        if metadata.get("exit_code") != 0 or not metadata.get("source_unchanged"):
            continue
        source = provenance.parent
        destination = PROFILES / label / source.name
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(provenance, destination / provenance.name)
        shutil.copy2(source / "haystack.txt", destination / "haystack.txt")
        log = (source / "run.log").read_text()
        with gzip.GzipFile(destination / "run.log.gz", "wb", mtime=0) as output:
            output.write(log.encode())
        records = json.loads((source / "instructions.json").read_text())
        paired = {}
        for record in records:
            profile = source / "gungraun" / record["profile"]
            operation = profile.parent.name.split(".", 1)[1]
            engine = profile.parent.name.split(".", 1)[0]
            target = destination / profile.parent.name
            target.mkdir(exist_ok=True)
            shutil.copy2(profile, target / profile.name)
            for artifact in profile.parent.glob("*"):
                if artifact.suffix in (".log", ".json"):
                    shutil.copy2(artifact, target / artifact.name)
            annotation = subprocess.check_output([
                str(ROOT / "target/measurement-tools/installed/bin/callgrind_annotate"),
                "--auto=no", "--inclusive=no", "--show=Ir", "--threshold=100",
                str(profile),
            ], text=True)
            (target / "self.txt").write_text(annotation)
            symbols = []
            for line in annotation.splitlines():
                match = re.match(r"^\s*([\d,]+)\s+\(\s*([\d.]+)%\)\s+(.+)$", line)
                if match and match[3] != "PROGRAM TOTALS":
                    symbols.append({
                        "Ir": int(match[1].replace(",", "")),
                        "percent": float(match[2]),
                        "symbol": match[3].split("::<", 1)[0],
                    })
            paired.setdefault(operation, {})[engine] = {
                "Ir": record["Ir"],
                "profile": str((target / profile.name).relative_to(ROOT)),
                "profile_sha256": hashlib.sha256(profile.read_bytes()).hexdigest(),
                "top_self": symbols[:3],
                "self_profile": str((target / "self.txt").relative_to(ROOT)),
            }
        for operation, engines in paired.items():
            if set(engines) != {"regexity", "reference"}:
                raise RuntimeError(f"incomplete measured pair: {label}/{source.name}/{operation}")
            parity = [
                line for line in log.splitlines()
                if line.startswith(f"FOCUSED_PARITY {operation.title().replace('_', '')} ")
            ]
            if operation == "is_match":
                parity = [line for line in log.splitlines()
                          if line.startswith("FOCUSED_PARITY IsMatch ")]
            cells.append({
                "source": label, "regime": source.name, "operation": operation,
                "matcher_commit": metadata["source_commits"]["regexity"],
                "bytes": metadata["input_bytes"],
                "input_sha256": metadata["input_sha256"],
                "source_unchanged": metadata["source_unchanged"],
                "regexity_Ir": engines["regexity"]["Ir"],
                "regex_Ir": engines["reference"]["Ir"],
                "regexity_over_regex": engines["regexity"]["Ir"] / engines["reference"]["Ir"],
                "parity": sorted(set(parity)),
                "ordered_span_parity": "FOCUSED_SPANS" in log,
                "provenance": str((destination / provenance.name).relative_to(ROOT)),
                "raw": engines,
            })
    return cells


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("labels", nargs="+")
    parser.add_argument("--final-pin")
    args = parser.parse_args()
    report = json.loads(REPORT.read_text())
    new = [cell for label in args.labels for cell in collect(label)]
    keys = {(cell["source"], cell["regime"], cell["operation"]) for cell in new}
    report["cells"] = [
        cell for cell in report["cells"]
        if (cell["source"], cell["regime"], cell["operation"]) not in keys
    ] + new
    baseline = {
        (cell["regime"], cell["operation"]): cell
        for cell in report["cells"]
        if cell["source"].startswith("original")
    }
    comparisons = []
    coverage = {}
    for cell in report["cells"]:
        source = cell["source"]
        coverage.setdefault(source, []).append(f"{cell['regime']}/{cell['operation']}")
        if source.startswith("original"):
            continue
        before = baseline.get((cell["regime"], cell["operation"]))
        if before is None:
            continue
        if before["input_sha256"] != cell["input_sha256"]:
            raise RuntimeError("before/after corpus fingerprints differ")
        comparisons.append({
            "candidate": source,
            "regime": cell["regime"],
            "operation": cell["operation"],
            "original_Ir": before["regexity_Ir"],
            "candidate_Ir": cell["regexity_Ir"],
            "candidate_over_original": cell["regexity_Ir"] / before["regexity_Ir"],
            "regexity_over_regex": cell["regexity_over_regex"],
        })
    report["coverage"] = {label: sorted(set(values)) for label, values in coverage.items()}
    report["comparisons"] = comparisons
    report["status"] = "actual_measurements_with_explicit_coverage"
    report["limits"] = [
        "Only cells explicitly listed in coverage have been measured; missing candidate regimes are not inferred.",
        "No P20 acceptance: the measured candidates remain slower than warmed regex on the dense Count fixture.",
        "The earlier 27843500/5346846 cold process-subtracted Count ratio is diagnostic only and is not mixed with these library counts.",
        "First invocation needed explicit environment passthrough; subsequent cells use committed runnable harness b8b0f4f.",
    ]
    if args.final_pin:
        subprocess.run([
            "git", "diff", "--exit-code", args.final_pin, "--",
            "crates/regexity", "crates/regexity_macros", "crates/regexity_macros_impl",
        ], cwd=ROOT, check=True)
        final = [cell for cell in report["cells"] if cell["source"].startswith("combined")]
        expected = {
            (f"{encoding}-{regime}", operation)
            for encoding in ("ascii", "utf8")
            for regime in ("dense", "early", "late", "miss")
            for operation in ("count", "is_match", "find", "captures")
        }
        observed = {(cell["regime"], cell["operation"]) for cell in final}
        if len(final) != 32 or observed != expected:
            raise RuntimeError("final source does not have the complete 32-pair envelope")
        regressions = [
            {
                "regime": cell["regime"],
                "operation": cell["operation"],
                "ratio": cell["regexity_Ir"] / baseline[cell["regime"], cell["operation"]]["regexity_Ir"],
            }
            for cell in final
            if cell["regexity_Ir"] > baseline[cell["regime"], cell["operation"]]["regexity_Ir"]
        ]
        report["final_measurement"] = {
            "source_pin": subprocess.check_output(
                ["git", "rev-parse", args.final_pin], cwd=ROOT, text=True
            ).strip(),
            "paired_cells": len(final),
            "raw_profiles": len(final) * 2,
            "all_sources_unchanged": all(cell["source_unchanged"] for cell in final),
            "all_ordered_span_parity": all(cell["ordered_span_parity"] for cell in final),
            "faster_than_regex_cells": sum(cell["regexity_over_regex"] < 1 for cell in final),
            "regressions_over_original": regressions,
            "dense_count": [
                {
                    "regime": cell["regime"],
                    "original_Ir": baseline[cell["regime"], "count"]["regexity_Ir"],
                    "final_Ir": cell["regexity_Ir"],
                    "reference_Ir": cell["regex_Ir"],
                    "final_over_reference": cell["regexity_over_regex"],
                }
                for cell in final if cell["regime"].endswith("-dense")
                and cell["operation"] == "count"
            ],
            "acceptance": "Not met: dense Count remains slower than warmed regex.",
        }
        report["status"] = "complete_final_source_32_pair_measurement"
    REPORT.write_text(json.dumps(report, indent=2) + "\n")
    for cell in new:
        print(cell["source"], cell["regime"], cell["operation"],
              cell["regexity_Ir"], cell["regex_Ir"], cell["regexity_over_regex"])


if __name__ == "__main__":
    main()
